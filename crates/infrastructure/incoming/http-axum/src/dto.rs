//! Boundary DTOs: the HTTP API's wire shapes.
//!
//! DTOs live in the incoming adapter that owns the boundary;
//! domain types are never exposed directly as API shapes.
//! TypeScript types are generated from these structs with ts-rs
//! (`just gen-types`, output committed under
//! `web/src/lib/api/generated/`); never hand-edit the generated
//! files. The export directory is controlled by the
//! `TS_RS_EXPORT_DIR` environment variable at test time.

use config::PublicConfig;
use domain::Note;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A note as returned by the API.
///
/// `id` is a string because JSON numbers cannot safely represent
/// all `i64` values in JavaScript. Timestamps are RFC 3339 UTC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NoteDto {
    /// Note identifier, as a decimal string.
    pub id: String,
    /// Note title.
    pub title: String,
    /// Note body.
    pub body: String,
    /// Creation time, RFC 3339 UTC.
    pub created_at: String,
    /// Last update time, RFC 3339 UTC.
    pub updated_at: String,
}

impl From<&Note> for NoteDto {
    fn from(note: &Note) -> Self {
        Self {
            id: note.id.get().to_string(),
            title: note.title.as_str().to_owned(),
            body: note.body.as_str().to_owned(),
            created_at: rfc3339(note.created_at_unix),
            updated_at: rfc3339(note.updated_at_unix),
        }
    }
}

/// Request body for creating a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateNoteRequest {
    /// Note title (1-200 characters after trimming).
    pub title: String,
    /// Note body (at most 10,000 characters; may be empty).
    pub body: String,
}

/// Request body for replacing a note. Same shape as creation:
/// `PUT` replaces the whole note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateNoteRequest {
    /// New title (1-200 characters after trimming).
    pub title: String,
    /// New body (at most 10,000 characters; may be empty).
    pub body: String,
}

/// The allowlisted public configuration served by `GET /api/config`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PublicConfigDto {
    /// Public application name.
    pub app_name: String,
    /// Environment name, for example `development` or `production`.
    pub environment: String,
}

impl From<&PublicConfig> for PublicConfigDto {
    fn from(config: &PublicConfig) -> Self {
        Self {
            app_name: config.app_name.clone(),
            environment: config.environment.clone(),
        }
    }
}

/// One field-level validation failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FieldErrorDto {
    /// The request field that failed validation.
    pub field: String,
    /// Human-readable explanation, safe to show to the user.
    pub message: String,
}

/// RFC 9457 problem details: the single HTTP error shape.
///
/// `code` is the stable machine-readable identifier clients switch
/// on; `detail` is human-readable and may change. `correlation_id`
/// matches the `x-correlation-id` response header and the server
/// log line for the same request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProblemDto {
    /// Problem type URI (`about:blank` when `code` carries the
    /// specific meaning, per RFC 9457).
    #[serde(rename = "type")]
    pub type_: String,
    /// Short summary of the problem type.
    pub title: String,
    /// HTTP status code.
    pub status: u16,
    /// Human-readable explanation of this occurrence.
    pub detail: String,
    /// Stable machine-readable error code.
    pub code: String,
    /// Correlation ID for log lookup.
    pub correlation_id: String,
    /// Field-level errors, present for validation failures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FieldErrorDto>>,
}

/// Formats Unix seconds as RFC 3339 UTC.
///
/// Stored timestamps always come from the database clock and are
/// in range; the epoch fallback keeps this panic-free regardless.
fn rfc3339(unix_seconds: i64) -> String {
    jiff::Timestamp::from_second(unix_seconds)
        .map_or_else(|_| "1970-01-01T00:00:00Z".to_owned(), |ts| ts.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{NoteBody, NoteId, NoteTitle};

    #[test]
    fn note_dto_serialises_to_the_wire_shape() {
        let note = Note {
            id: NoteId::new(42).unwrap(),
            title: NoteTitle::new("Hello").unwrap(),
            body: NoteBody::new("World").unwrap(),
            created_at_unix: 1_700_000_000,
            updated_at_unix: 1_700_000_060,
        };
        let json = serde_json::to_value(NoteDto::from(&note)).unwrap();
        assert_eq!(json["id"], "42");
        assert_eq!(json["title"], "Hello");
        assert_eq!(json["created_at"], "2023-11-14T22:13:20Z");
        assert_eq!(json["updated_at"], "2023-11-14T22:14:20Z");
    }

    #[test]
    fn problem_dto_omits_errors_when_absent() {
        let problem = ProblemDto {
            type_: "about:blank".to_owned(),
            title: "Not Found".to_owned(),
            status: 404,
            detail: "note not found".to_owned(),
            code: "not_found".to_owned(),
            correlation_id: "abc".to_owned(),
            errors: None,
        };
        let json = serde_json::to_value(&problem).unwrap();
        assert_eq!(json["type"], "about:blank");
        assert!(json.get("errors").is_none());
        // Round-trip: the shape clients parse is the shape we emit.
        let parsed: ProblemDto = serde_json::from_value(json).unwrap();
        assert_eq!(parsed, problem);
    }

    #[test]
    fn create_request_round_trips() {
        let request = CreateNoteRequest {
            title: "T".to_owned(),
            body: "B".to_owned(),
        };
        let json = serde_json::to_string(&request).unwrap();
        let parsed: CreateNoteRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, request);
    }
}
