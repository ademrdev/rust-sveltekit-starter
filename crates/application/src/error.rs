//! Port and application error types.
//!
//! Errors respect the hexagon: outgoing adapters map driver errors
//! into [`RepositoryError`], which deliberately carries no driver
//! detail strings, and the service maps that into
//! [`ApplicationError`] for incoming adapters to render.

use domain::DomainError;
use thiserror::Error;

/// Failure reported by an outgoing port.
///
/// Source-free on purpose: the adapter logs or discards driver
/// detail at its own boundary, and nothing about the storage
/// technology (SQLSTATEs, file paths, connection strings) can leak
/// into the application or, from there, into an API response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RepositoryError {
    /// The requested row does not exist.
    #[error("not found")]
    NotFound,

    /// The operation conflicts with the current stored state
    /// (for example a uniqueness or optimistic-locking conflict).
    #[error("conflict with current state")]
    Conflict,

    /// Storage is unavailable or failed in a way the caller cannot
    /// act on beyond retrying later.
    #[error("storage unavailable")]
    Unavailable,
}

/// Failure of an application use case, as incoming adapters see it.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ApplicationError {
    /// Input violated a domain rule.
    #[error(transparent)]
    Domain(#[from] DomainError),

    /// The requested note does not exist.
    #[error("note not found")]
    NotFound,

    /// The operation conflicts with the current state.
    #[error("conflict with current state")]
    Conflict,

    /// The actor is not authenticated. No use case returns this
    /// yet; it exists so the HTTP auth seam and future authorisation
    /// checks have a typed error to return.
    #[error("unauthorized")]
    Unauthorized,

    /// Storage is unavailable; retrying later may succeed.
    #[error("storage unavailable")]
    Unavailable,
}

impl From<RepositoryError> for ApplicationError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::Conflict => Self::Conflict,
            RepositoryError::Unavailable => Self::Unavailable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_errors_map_to_application_errors() {
        assert_eq!(
            ApplicationError::from(RepositoryError::NotFound),
            ApplicationError::NotFound
        );
        assert_eq!(
            ApplicationError::from(RepositoryError::Conflict),
            ApplicationError::Conflict
        );
        assert_eq!(
            ApplicationError::from(RepositoryError::Unavailable),
            ApplicationError::Unavailable
        );
    }
}
