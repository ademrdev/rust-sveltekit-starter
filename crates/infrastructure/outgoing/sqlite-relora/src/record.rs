//! The Relora model for the `notes` table and its conversion to
//! and from domain types.
//!
//! ORM types live here and only here: nothing Relora-shaped crosses
//! into `domain` or `application`.

use application::RepositoryError;
use domain::{NewNote, Note, NoteBody, NoteId, NoteTitle};
use jiff::Timestamp;
use relora::Model;

/// One row of the `notes` table.
///
/// `created_at`/`updated_at` are managed columns: excluded from
/// the generated `NewNoteRecord`/`UpdateNoteRecord`, stamped by
/// Relora (client-side on SQLite) and bumped on every update.
#[derive(Debug, Clone, PartialEq, Eq, Model)]
#[relora(table = "notes")]
pub struct NoteRecord {
    /// Generated primary key.
    #[relora(primary_key, generated)]
    pub id: i64,
    /// Note title text (domain-validated before it reaches here).
    pub title: String,
    /// Note body text (domain-validated before it reaches here).
    pub body: String,
    /// Creation timestamp, stored as RFC 3339 UTC text.
    #[relora(created_at)]
    pub created_at: Timestamp,
    /// Last-update timestamp, stored as RFC 3339 UTC text.
    #[relora(updated_at)]
    pub updated_at: Timestamp,
}

impl NoteRecord {
    /// Converts a stored row into a domain [`Note`].
    ///
    /// Stored values were domain-validated on the way in, so a
    /// conversion failure means the database was written outside
    /// the application; that is reported as
    /// [`RepositoryError::Unavailable`] rather than leaking an
    /// invalid domain value.
    pub fn into_domain(self) -> Result<Note, RepositoryError> {
        Ok(Note {
            id: NoteId::new(self.id).map_err(|_| RepositoryError::Unavailable)?,
            title: NoteTitle::new(self.title).map_err(|_| RepositoryError::Unavailable)?,
            body: NoteBody::new(self.body).map_err(|_| RepositoryError::Unavailable)?,
            created_at_unix: self.created_at.as_second(),
            updated_at_unix: self.updated_at.as_second(),
        })
    }
}

/// Builds the insert shape from validated domain input.
pub fn new_record(input: NewNote) -> NewNoteRecord {
    NewNoteRecord {
        title: input.title.into_string(),
        body: input.body.into_string(),
    }
}

/// Builds the partial-update shape from validated domain input.
/// Both fields are always set: the port replaces the whole note.
pub fn update_record(input: NewNote) -> UpdateNoteRecord {
    UpdateNoteRecord {
        title: Some(input.title.into_string()),
        body: Some(input.body.into_string()),
    }
}

/// Maps a Relora error into the port error type.
///
/// Only the coarse kind crosses the boundary; driver detail stays
/// in this adapter. Note the update/delete paths map
/// `Error::Conflict` to [`RepositoryError::NotFound`] separately:
/// with no version column, a conflict there can only mean the row
/// is gone.
pub fn map_error(error: &relora::Error) -> RepositoryError {
    match error.kind() {
        relora::core::ErrorKind::NotFound => RepositoryError::NotFound,
        relora::core::ErrorKind::Conflict | relora::core::ErrorKind::Constraint => {
            RepositoryError::Conflict
        }
        _ => RepositoryError::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> NoteRecord {
        NoteRecord {
            id: 7,
            title: "Title".to_owned(),
            body: "Body".to_owned(),
            created_at: Timestamp::from_second(1_700_000_000).unwrap(),
            updated_at: Timestamp::from_second(1_700_000_100).unwrap(),
        }
    }

    #[test]
    fn record_converts_to_domain_with_unix_timestamps() {
        let note = record().into_domain().unwrap();
        assert_eq!(note.id.get(), 7);
        assert_eq!(note.title.as_str(), "Title");
        assert_eq!(note.created_at_unix, 1_700_000_000);
        assert_eq!(note.updated_at_unix, 1_700_000_100);
    }

    #[test]
    fn invalid_stored_values_are_unavailable_not_invalid_domain() {
        let mut bad = record();
        bad.title = "   ".to_owned();
        assert_eq!(bad.into_domain(), Err(RepositoryError::Unavailable));
    }
}
