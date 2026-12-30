//! Ports: the traits outgoing adapters implement.
//!
//! Ports are defined by the application, in application terms.
//! An adapter that cannot honour a port's contract must map its
//! failure into [`RepositoryError`]; it must not widen the port
//! with storage-specific concepts.

use async_trait::async_trait;
use domain::{NewNote, Note, NoteId};

use crate::RepositoryError;

/// Storage for notes.
///
/// Implementations must return notes newest first from
/// [`NoteRepository::list`] (creation time descending, id
/// descending as the tiebreak, so ordering is deterministic even
/// within one second).
#[async_trait]
pub trait NoteRepository: Send + Sync {
    /// Stores a new note and returns it with its generated id and
    /// timestamps.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::Conflict`] on a uniqueness
    /// conflict, or [`RepositoryError::Unavailable`] when storage
    /// fails.
    async fn create(&self, input: NewNote) -> Result<Note, RepositoryError>;

    /// Lists all notes, newest first.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::Unavailable`] when storage fails.
    async fn list(&self) -> Result<Vec<Note>, RepositoryError>;

    /// Fetches one note by id, or `None` when it does not exist.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::Unavailable`] when storage fails.
    async fn get(&self, id: NoteId) -> Result<Option<Note>, RepositoryError>;

    /// Replaces a note's title and body, returning the stored note.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::NotFound`] when the note does not
    /// exist, [`RepositoryError::Conflict`] on a state conflict, or
    /// [`RepositoryError::Unavailable`] when storage fails.
    async fn update(&self, id: NoteId, input: NewNote) -> Result<Note, RepositoryError>;

    /// Deletes a note, returning whether a note was deleted.
    ///
    /// Deleting a missing note is not an error; it returns `false`
    /// so callers decide whether absence matters to them.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::Unavailable`] when storage fails.
    async fn delete(&self, id: NoteId) -> Result<bool, RepositoryError>;
}

/// Outcome of applying pending migrations.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationReport {
    /// Identifiers (`<version>_<name>`) of migrations applied by
    /// this run, in application order. Empty when the schema was
    /// already up to date, which is what makes re-running safe.
    pub applied: Vec<String>,
}

/// Applied versus pending migrations, without applying anything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationStatus {
    /// Identifiers of migrations already applied, in version order.
    pub applied: Vec<String>,
    /// Identifiers of migrations not yet applied, in version order.
    pub pending: Vec<String>,
}

/// Explicit, forward-only schema migrations.
///
/// Migrations run only when an operator asks (the CLI `migrate`
/// command), never automatically on website startup. The website
/// observes via [`ReadinessCheck`] and reports not-ready while
/// migrations are pending; it does not mutate the schema.
#[async_trait]
pub trait MigrationRunner: Send + Sync {
    /// Applies every pending migration, in version order.
    /// Idempotent: running again with nothing pending applies
    /// nothing and succeeds.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::Unavailable`] when a migration
    /// cannot be applied or the schema state is invalid (for
    /// example an already-applied migration was edited).
    async fn run(&self) -> Result<MigrationReport, RepositoryError>;

    /// Reports applied and pending migrations without changing
    /// anything.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::Unavailable`] when the schema
    /// state cannot be read.
    async fn status(&self) -> Result<MigrationStatus, RepositoryError>;
}

/// Whether the service may take traffic.
///
/// The website binary exposes this as `GET /ready`. For the
/// database adapters, ready means storage answers and no
/// migrations are pending.
#[async_trait]
pub trait ReadinessCheck: Send + Sync {
    /// Succeeds when the service is ready.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryError::Unavailable`] when not ready,
    /// for any reason (storage down, migrations pending, ...).
    async fn check(&self) -> Result<(), RepositoryError>;
}
