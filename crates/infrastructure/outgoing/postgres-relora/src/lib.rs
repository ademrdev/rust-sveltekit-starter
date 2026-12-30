//! PostgreSQL outgoing adapter, built on Relora.
//!
//! # Purpose
//!
//! Implements the application ports over PostgreSQL:
//! [`PostgresNoteRepository`] ([`NoteRepository`]) and
//! [`PostgresMigrator`] ([`MigrationRunner`] + [`ReadinessCheck`]).
//! Migrations live in this crate's `migrations/` directory and are
//! embedded in the binary at compile time. This is the tested
//! alternative to the default SQLite adapter: choose it when the
//! project needs concurrent writers, multiple instances, or
//! managed-database operations.
//!
//! # Boundaries
//!
//! Relora models and driver errors stay inside this crate. The
//! repository converts rows to domain types and maps Relora errors
//! into the source-free [`RepositoryError`]; nothing
//! storage-shaped leaks inwards. The adapter receives its
//! connection string from the composition root (sourced from
//! `DATABASE_URL`, a secret) and reads no environment itself.
//!
//! # Removal
//!
//! To remove PostgreSQL: delete this crate, its workspace member
//! and dependency entries, the `postgres` feature wiring, the
//! `DATABASE_URL` variable, the PostgreSQL arms in the binaries,
//! and the PostgreSQL service from CI. See the checklist in the
//! root README.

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

use application::{
    MigrationReport, MigrationRunner, MigrationStatus, NoteRepository, ReadinessCheck,
    RepositoryError,
};
use async_trait::async_trait;
use domain::{NewNote, Note, NoteId};
use relora::Database;
use relora::migrate::Migrator;
use thiserror::Error;

use record::{NoteRecord, map_error, new_record, update_record};

/// Failure to connect to the database at startup.
///
/// Distinct from [`RepositoryError`]: connecting happens in the
/// composition root, where a detailed, human-readable startup
/// error is exactly what the operator needs. Relora's error
/// display never includes the connection string or data values.
#[derive(Debug, Error)]
pub enum AdapterError {
    /// Relora could not connect.
    #[error(transparent)]
    Relora(#[from] relora::Error),

    /// The embedded migrations are invalid. This is a build-time
    /// defect in the shipped migration files, not a runtime state.
    #[error("embedded migrations are invalid: {0}")]
    Migrations(#[from] relora::migrate::Error),
}

/// Note storage over PostgreSQL via Relora.
#[derive(Debug, Clone)]
pub struct PostgresNoteRepository {
    db: Database,
}

impl PostgresNoteRepository {
    /// Connects to PostgreSQL using a `postgres://` connection
    /// string. The string is a secret: it is never logged.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError`] when the connection string is
    /// malformed or the database cannot be reached.
    pub async fn connect(url: &str) -> Result<Self, AdapterError> {
        Ok(Self {
            db: Database::connect(url).await?,
        })
    }

    /// Wraps an already-open Relora database handle.
    #[must_use]
    pub fn from_database(db: Database) -> Self {
        Self { db }
    }

    /// A migrator sharing this repository's connection pool, so
    /// the composition root connects exactly once.
    #[must_use]
    pub fn migrator(&self) -> PostgresMigrator {
        PostgresMigrator {
            db: self.db.clone(),
        }
    }
}

#[async_trait]
impl NoteRepository for PostgresNoteRepository {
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
pub struct PostgresMigrator {
    db: Database,
}

impl PostgresMigrator {
    /// Builds the Relora migrator from the embedded migration
    /// files in this crate's `migrations/` directory.
    fn migrator() -> Result<Migrator, RepositoryError> {
        Migrator::embedded(relora::migrations!("./migrations"))
            .map_err(|_| RepositoryError::Unavailable)
    }
}

#[async_trait]
impl MigrationRunner for PostgresMigrator {
    async fn run(&self) -> Result<MigrationReport, RepositoryError> {
        let report = Self::migrator()?
            .run(self.db.pool())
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
            .status(self.db.pool())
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
impl ReadinessCheck for PostgresMigrator {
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

    /// Integration test against a real PostgreSQL. Ignored by
    /// default; CI runs it explicitly with `DATABASE_URL` pointing
    /// at a throwaway database:
    /// `cargo test -p outgoing-postgres-relora -- --ignored`.
    /// It migrates (idempotently), exercises CRUD, and cleans up
    /// the rows it created.
    #[tokio::test]
    #[ignore = "requires DATABASE_URL pointing at a real PostgreSQL"]
    async fn crud_round_trip_against_real_postgres() {
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let repository = PostgresNoteRepository::connect(&url).await.unwrap();
        let migrator = repository.migrator();

        migrator.run().await.unwrap();
        let second_run = migrator.run().await.unwrap();
        assert!(second_run.applied.is_empty(), "migrations idempotent");
        migrator.check().await.unwrap();

        let created = repository
            .create(NewNote::new("Postgres note", "body").unwrap())
            .await
            .unwrap();
        assert!(created.id.get() > 0);
        assert!(created.created_at_unix > 0);

        let fetched = repository.get(created.id).await.unwrap().unwrap();
        assert_eq!(fetched.title.as_str(), "Postgres note");

        let updated = repository
            .update(created.id, NewNote::new("Renamed", "new body").unwrap())
            .await
            .unwrap();
        assert_eq!(updated.title.as_str(), "Renamed");

        assert!(repository.delete(created.id).await.unwrap());
        assert!(!repository.delete(created.id).await.unwrap());
        assert_eq!(
            repository
                .update(created.id, NewNote::new("Nope", "").unwrap())
                .await
                .unwrap_err(),
            RepositoryError::NotFound
        );
    }
}
