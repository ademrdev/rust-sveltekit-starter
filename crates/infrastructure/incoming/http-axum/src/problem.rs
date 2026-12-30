//! RFC 9457 `application/problem+json` error responses.
//!
//! One error shape for the whole API, with stable machine-readable
//! codes. Internal errors return a generic detail; the real error
//! is logged once, here at the boundary, with the correlation ID
//! (rule 6). Nothing driver- or storage-shaped reaches the client.

use application::ApplicationError;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use domain::DomainError;

use crate::dto::{FieldErrorDto, ProblemDto};

/// An error response in problem+json shape, ready to return from
/// a handler or extractor rejection.
#[derive(Debug)]
pub struct ProblemResponse {
    status: StatusCode,
    code: &'static str,
    detail: String,
    errors: Option<Vec<FieldErrorDto>>,
    correlation_id: String,
    /// Detail for the log line only; never serialised. Holds the
    /// real error for 500s, whose client detail stays generic.
    log_detail: Option<String>,
}

impl ProblemResponse {
    /// Builds a problem response from its parts.
    fn new(
        status: StatusCode,
        code: &'static str,
        detail: impl Into<String>,
        correlation_id: String,
    ) -> Self {
        Self {
            status,
            code,
            detail: detail.into(),
            errors: None,
            correlation_id,
            log_detail: None,
        }
    }

    /// 404, code `not_found`.
    #[must_use]
    pub fn not_found(correlation_id: String) -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "the requested resource was not found",
            correlation_id,
        )
    }

    /// 401, code `unauthorized`. Returned by the authentication
    /// extractor seam when a project adds auth and the request
    /// carries no valid credentials.
    #[must_use]
    pub fn unauthorized(correlation_id: String) -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "authentication is required",
            correlation_id,
        )
    }

    /// 422, code `validation_failed`, with per-field errors.
    #[must_use]
    pub fn validation(errors: Vec<FieldErrorDto>, correlation_id: String) -> Self {
        let mut problem = Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
            "request validation failed",
            correlation_id,
        );
        problem.errors = Some(errors);
        problem
    }

    /// 400, code `bad_request`, for malformed request bodies.
    #[must_use]
    pub fn bad_request(detail: impl Into<String>, correlation_id: String) -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "bad_request",
            detail,
            correlation_id,
        )
    }

    /// 415, code `unsupported_media_type`.
    #[must_use]
    pub fn unsupported_media_type(correlation_id: String) -> Self {
        Self::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
            "expected a JSON request body",
            correlation_id,
        )
    }

    /// 503, code `not_ready`, for the readiness endpoint while
    /// storage is down or migrations are pending.
    #[must_use]
    pub fn not_ready(correlation_id: String) -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            "service is not ready",
            correlation_id,
        )
    }

    /// Maps an application error to its pinned status and code.
    ///
    /// This table is the contract; tests pin every row.
    #[must_use]
    pub fn from_application_error(error: ApplicationError, correlation_id: String) -> Self {
        match error {
            ApplicationError::Domain(domain) => {
                Self::validation(vec![field_error(&domain)], correlation_id)
            }
            ApplicationError::NotFound => Self::not_found(correlation_id),
            ApplicationError::Conflict => Self::new(
                StatusCode::CONFLICT,
                "conflict",
                "the request conflicts with the current state",
                correlation_id,
            ),
            ApplicationError::Unauthorized => Self::unauthorized(correlation_id),
            ApplicationError::Unavailable => {
                let mut problem = Self::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "an internal error occurred",
                    correlation_id,
                );
                problem.log_detail = Some(error.to_string());
                problem
            }
        }
    }

    /// The HTTP status this problem will be returned with.
    #[must_use]
    pub const fn status(&self) -> StatusCode {
        self.status
    }

    /// The stable machine-readable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }
}

/// Maps a domain validation error to the request field it came
/// from, so clients can highlight the right input.
#[must_use]
pub fn field_error(error: &DomainError) -> FieldErrorDto {
    let field = match error {
        DomainError::InvalidNoteId(_) => "id",
        DomainError::TitleEmpty | DomainError::TitleTooLong { .. } => "title",
        DomainError::BodyTooLong { .. } => "body",
    };
    FieldErrorDto {
        field: field.to_owned(),
        message: error.to_string(),
    }
}

impl IntoResponse for ProblemResponse {
    fn into_response(self) -> Response {
        // Log once, at the boundary, with the correlation ID.
        // Server errors carry the real detail in the log only;
        // client errors are expected traffic, logged quietly.
        let log_detail = self.log_detail.as_deref().unwrap_or(&self.detail);
        if self.status.is_server_error() {
            tracing::error!(
                status = self.status.as_u16(),
                code = self.code,
                correlation_id = %self.correlation_id,
                detail = %log_detail,
                "request failed"
            );
        } else if self.status == StatusCode::NOT_FOUND {
            tracing::info!(
                status = self.status.as_u16(),
                code = self.code,
                correlation_id = %self.correlation_id,
                "request not found"
            );
        } else {
            tracing::warn!(
                status = self.status.as_u16(),
                code = self.code,
                correlation_id = %self.correlation_id,
                detail = %log_detail,
                "request rejected"
            );
        }

        let dto = ProblemDto {
            type_: "about:blank".to_owned(),
            title: self.status.canonical_reason().unwrap_or("Error").to_owned(),
            status: self.status.as_u16(),
            detail: self.detail,
            code: self.code.to_owned(),
            correlation_id: self.correlation_id,
            errors: self.errors,
        };
        let body =
            serde_json::to_string(&dto).unwrap_or_else(|_| "{\"code\":\"internal\"}".to_owned());
        Response::builder()
            .status(self.status)
            .header(header::CONTENT_TYPE, "application/problem+json")
            .body(axum::body::Body::from(body))
            .unwrap_or_else(|_| {
                // Building a response from a status, one header and
                // a string body cannot realistically fail; stay
                // panic-free anyway.
                let mut response = Response::new(axum::body::Body::empty());
                *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                response
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn application_error_mapping_table_is_pinned() {
        let cases = [
            (
                ApplicationError::Domain(DomainError::TitleEmpty),
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
            ),
            (
                ApplicationError::NotFound,
                StatusCode::NOT_FOUND,
                "not_found",
            ),
            (ApplicationError::Conflict, StatusCode::CONFLICT, "conflict"),
            (
                ApplicationError::Unauthorized,
                StatusCode::UNAUTHORIZED,
                "unauthorized",
            ),
            (
                ApplicationError::Unavailable,
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
            ),
        ];
        for (error, status, code) in cases {
            let problem = ProblemResponse::from_application_error(error, "corr".to_owned());
            assert_eq!(problem.status(), status);
            assert_eq!(problem.code(), code);
        }
    }

    #[test]
    fn domain_errors_name_their_field() {
        assert_eq!(field_error(&DomainError::TitleEmpty).field, "title");
        assert_eq!(
            field_error(&DomainError::BodyTooLong {
                max: 10_000,
                actual: 10_001
            })
            .field,
            "body"
        );
        assert_eq!(field_error(&DomainError::InvalidNoteId(0)).field, "id");
    }
}
