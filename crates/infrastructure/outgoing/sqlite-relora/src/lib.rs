//! SQLite outgoing adapter, built on Relora.
//!
//! # Purpose
//!
//! Implements the application ports over a SQLite database:
//! [`SqliteNoteRepository`] ([`NoteRepository`]) and
//! [`SqliteMigrator`] ([`MigrationRunner`] + [`ReadinessCheck`]).
//! Migrations live in this crate's `migrations/` directory and are
//! embedded in the binary at compile time. This is the template's
//! default backend: it runs with no external service.
//!
//! # Boundaries
//!
//! Relora models and driver errors stay inside this crate. The
//! repository converts rows to domain types and maps Relora errors
//! into the source-free [`RepositoryError`]; nothing
//! storage-shaped leaks inwards. The adapter receives its database
//! path from the composition root and reads no environment itself.
//!
//! SQLite operational notes: run a single instance against one
//! file on a persistent volume, and back the file up (for example
//! with Litestream). If the project outgrows that, keep the
//! PostgreSQL adapter instead.
//!
//! # Removal
//!
//! To remove SQLite: delete this crate, its workspace member and
//! dependency entries, the `sqlite` feature wiring, the
//! `APP_SQLITE_PATH` variable, and the SQLite arms in the binaries.
//! See the checklist in the root README.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod record;

use std::path::Path;

use application::{
    MigrationReport, MigrationRunner, MigrationStatus, NoteRepository, ReadinessCheck,
    RepositoryError,
};
use async_trait::async_trait;
use domain::{NewNote, Note, NoteId};
use relora::migrate::Migrator;
use relora::sqlite::Database;
use thiserror::Error;

use record::{NoteRecord, map_error, new_record, update_record};

/// Failure to open the database at startup.
///
/// Distinct from [`RepositoryError`]: connecting happens in the
/// composition root, where a detailed, human-readable startup
/// error is exactly what the operator needs. Relora's error
/// display never includes connection strings or data values.
#[derive(Debug, Error)]
pub enum AdapterError {
    /// Relora could not open the database.
    #[error(transparent)]
    Relora(#[from] relora::Error),

    /// The database file's parent directory could not be created.
    #[error("could not create database directory: {0}")]
    Io(#[from] std::io::Error),

    /// The embedded migrations are invalid. This is a build-time
    /// defect in the shipped migration files, not a runtime state.
    #[error("embedded migrations are invalid: {0}")]
    Migrations(#[from] relora::migrate::Error),
}

/// Note storage over SQLite via Relora.
#[derive(Debug, Clone)]
pub struct SqliteNoteRepository {
    db: Database,
}

impl SqliteNoteRepository {
    /// Opens (creating if needed) the SQLite database at `path`.
    /// Parent directories are created. The special path
    /// `:memory:` opens a private in-memory database, which is
    /// useful in tests and vanishes when the pool closes.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError`] when the directory cannot be
    /// created or the database cannot be opened.
    pub async fn connect(path: &str) -> Result<Self, AdapterError> {
        let db = if path == ":memory:" {
            Database::in_memory().await?
        } else {
            if let Some(parent) = Path::new(path)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent)?;
            }
            Database::connect_path(path, relora::sqlite::DatabaseOptions::default()).await?
        };
        Ok(Self { db })
    }

    /// Wraps an already-open Relora database handle.
    #[must_use]
    pub fn from_database(db: Database) -> Self {
        Self { db }
    }

    /// A migrator sharing this repository's connection pool, so
    /// the composition root opens the database exactly once.
    #[must_use]
    pub fn migrator(&self) -> SqliteMigrator {
        SqliteMigrator {
            db: self.db.clone(),
        }
    }
}

#[async_trait]
impl NoteRepository for SqliteNoteRepository {
    async fn create(&self, input: NewNote) -> Result<Note, RepositoryError> {
        let record = NoteRecord::insert(&self.db, new_record(input))
            .await
            .map_err(|error| map_error(&error))?;
        record.into_domain()
    }

    async fn list(&self) -> Result<Vec<Note>, RepositoryError> {
        // `fetch_stream` rather than `fetch_all`: the stream is
        // explicitly `Send`, while `fetch_all`'s future does not
        // satisfy async-trait's `Send` bound (rust#100013).
        let mut stream = NoteRecord::query()
            .order_by(NoteRecord::CREATED_AT.desc())
            .order_by(NoteRecord::ID.desc())
            .fetch_stream(&self.db)
            .map_err(|error| map_error(&error))?;
        let mut notes = Vec::new();
        while let Some(record) = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await {
            let record = record.map_err(|error| map_error(&error))?;
            notes.push(record.into_domain()?);
        }
        Ok(notes)
    }

    async fn get(&self, id: NoteId) -> Result<Option<Note>, RepositoryError> {
        let record = NoteRecord::find(&self.db, id.get())
            .await
            .map_err(|error| map_error(&error))?;
        record.map(NoteRecord::into_domain).transpose()
    }

    async fn update(&self, id: NoteId, input: NewNote) -> Result<Note, RepositoryError> {
        let record = NoteRecord::update(&self.db, id.get(), update_record(input))
            .await
            .map_err(|error| match map_error(&error) {
                // No version column: a conflict here means the row
                // is gone, which the port calls NotFound.
                RepositoryError::Conflict => RepositoryError::NotFound,
                other => other,
            })?;
        record.into_domain()
    }

    async fn delete(&self, id: NoteId) -> Result<bool, RepositoryError> {
        match NoteRecord::delete_by_id(&self.db, id.get()).await {
            Ok(_) => Ok(true),
            Err(error) if map_error(&error) == RepositoryError::Conflict => Ok(false),
            Err(error) => Err(map_error(&error)),
        }
    }
}

/// Embedded migrations plus readiness, over the same pool.
///
/// Migrations are explicit and forward-only in operation: this
/// type applies them only when [`MigrationRunner::run`] is called
/// (the CLI `migrate` command). Readiness merely observes.
#[derive(Debug, Clone)]
pub struct SqliteMigrator {
    db: Database,
}

impl SqliteMigrator {
    /// Builds the Relora migrator from the embedded migration
    /// files in this crate's `migrations/` directory.
    fn migrator() -> Result<Migrator, RepositoryError> {
        Migrator::embedded(relora::migrations!("./migrations"))
            .map_err(|_| RepositoryError::Unavailable)
    }
}

#[async_trait]
impl MigrationRunner for SqliteMigrator {
    async fn run(&self) -> Result<MigrationReport, RepositoryError> {
        let report = Self::migrator()?
            .run_sqlite(self.db.pool())
            .await
            .map_err(|_| RepositoryError::Unavailable)?;
        Ok(MigrationReport {
            applied: report
                .applied
                .iter()
                .map(|migration| format!("{}_{}", migration.version, migration.name))
                .collect(),
        })
    }

    async fn status(&self) -> Result<MigrationStatus, RepositoryError> {
        let status = Self::migrator()?
            .status_sqlite(self.db.pool())
            .await
            .map_err(|_| RepositoryError::Unavailable)?;
        Ok(MigrationStatus {
            applied: status
                .applied
                .iter()
                .map(|migration| format!("{}_{}", migration.version, migration.name))
                .collect(),
            pending: status
                .pending
                .iter()
                .map(relora::migrate::Migration::id)
                .collect(),
        })
    }
}

#[async_trait]
impl ReadinessCheck for SqliteMigrator {
    async fn check(&self) -> Result<(), RepositoryError> {
        // Ready means: storage answers and no migrations pending.
        // The website reports not-ready instead of migrating.
        let status = self.status().await?;
        if status.pending.is_empty() {
            Ok(())
        } else {
            Err(RepositoryError::Unavailable)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn migrated_repository() -> SqliteNoteRepository {
        let repository = SqliteNoteRepository::connect(":memory:").await.unwrap();
        repository.migrator().run().await.unwrap();
        repository
    }

    fn input(title: &str) -> NewNote {
        NewNote::new(title, "body").unwrap()
    }

    #[tokio::test]
    async fn migrations_are_idempotent_and_status_reports() {
        let repository = SqliteNoteRepository::connect(":memory:").await.unwrap();
        let migrator = repository.migrator();

        let before = migrator.status().await.unwrap();
        assert_eq!(before.applied, Vec::<String>::new());
        assert_eq!(before.pending, vec!["20261231050000_create_notes"]);
        assert!(migrator.check().await.is_err(), "pending = not ready");

        let first = migrator.run().await.unwrap();
        assert_eq!(first.applied, vec!["20261231050000_create_notes"]);

        let second = migrator.run().await.unwrap();
        assert!(second.applied.is_empty(), "re-running applies nothing");

        let after = migrator.status().await.unwrap();
        assert_eq!(after.applied, vec!["20261231050000_create_notes"]);
        assert_eq!(after.pending, Vec::<String>::new());
        migrator.check().await.unwrap();
    }

    #[tokio::test]
    async fn crud_round_trip_against_real_sqlite() {
        let repository = migrated_repository().await;

        let first = repository.create(input("First")).await.unwrap();
        let second = repository.create(input("Second")).await.unwrap();
        assert!(second.id.get() > first.id.get());
        assert!(first.created_at_unix > 0);

        let listed = repository.list().await.unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].id, second.id, "newest first");

        let fetched = repository.get(first.id).await.unwrap().unwrap();
        assert_eq!(fetched.title.as_str(), "First");

        let updated = repository
            .update(first.id, NewNote::new("Renamed", "new body").unwrap())
            .await
            .unwrap();
        assert_eq!(updated.title.as_str(), "Renamed");
        assert_eq!(updated.body.as_str(), "new body");
        assert!(updated.updated_at_unix >= first.updated_at_unix);

        assert!(repository.delete(first.id).await.unwrap());
        assert!(!repository.delete(first.id).await.unwrap());
        assert!(repository.get(first.id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn update_missing_note_is_not_found() {
        let repository = migrated_repository().await;
        let err = repository
            .update(NoteId::new(999).unwrap(), input("Nope"))
            .await
            .unwrap_err();
        assert_eq!(err, RepositoryError::NotFound);
    }
}
