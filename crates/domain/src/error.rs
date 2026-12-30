//! Domain validation errors.

use thiserror::Error;

/// A domain rule was violated while constructing a value object.
///
/// Variants are deliberately field-shaped so incoming adapters can
/// map them to per-field validation errors without parsing messages.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    /// Note identifiers are positive; zero and negatives are invalid.
    #[error("note id must be positive, got {0}")]
    InvalidNoteId(i64),

    /// A note title was empty after trimming whitespace.
    #[error("note title must not be empty")]
    TitleEmpty,

    /// A note title exceeded the maximum length, in characters.
    #[error("note title must be at most {max} characters, got {actual}")]
    TitleTooLong {
        /// Maximum allowed length, in characters.
        max: usize,
        /// Actual length after trimming, in characters.
        actual: usize,
    },

    /// A note body exceeded the maximum length, in characters.
    #[error("note body must be at most {max} characters, got {actual}")]
    BodyTooLong {
        /// Maximum allowed length, in characters.
        max: usize,
        /// Actual length, in characters.
        actual: usize,
    },
}
