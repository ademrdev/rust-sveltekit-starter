//! CLI incoming adapter, built on clap.
//!
//! # Purpose
//!
//! Exposes the same application core as the HTTP adapter through
//! a command-line interface, proving the core is
//! transport-independent. It also owns the operator commands that
//! must never happen implicitly: `migrate` (explicit schema
//! migrations), `migrate status`, and `seed` (development-only
//! sample data).
//!
//! [`run`] returns the output text instead of printing, so the
//! binary owns stdout/stderr and exit codes, and tests can assert
//! on output without capturing streams. Exit-code convention:
//! 0 success, 1 runtime failure ([`CliError::exit_code`]),
//! 2 usage error (clap handles this during parsing).
//!
//! # Boundaries
//!
//! Depends on `application` and `domain` only. It reads no
//! environment and opens no database: the composition root wires
//! the service and migrator and decides whether seeding is
//! allowed in this environment.
//!
//! # Removal
//!
//! The `notes` subcommands are part of the removable example
//! slice. `migrate`/`seed` are template infrastructure; keep them
//! (repointed at your migrator) even after removing the example.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use application::{Actor, ApplicationError, MigrationRunner, NoteRepository, NotesService};
use clap::{Parser, Subcommand};
use domain::{DomainError, NewNote, Note, NoteId};
use thiserror::Error;

/// Command-line interface for the application.
///
/// Parsed by the `cli` binary; `--help` output is generated from
/// these doc comments.
#[derive(Debug, Parser)]
#[command(version, about = "Operate the application from the command line")]
pub struct Cli {
    /// The subcommand to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Manage notes (example slice).
    Notes {
        /// The notes operation.
        #[command(subcommand)]
        command: NotesCommand,
    },
    /// Apply pending database migrations, or inspect them with
    /// `migrate status`. Migrations are explicit and forward-only;
    /// nothing migrates automatically on startup.
    Migrate {
        /// Optional migrate operation; omitted means "apply".
        #[command(subcommand)]
        command: Option<MigrateCommand>,
    },
    /// Insert sample notes for local development. Refuses to run
    /// in production and does nothing when notes already exist.
    Seed,
}

/// Notes operations.
#[derive(Debug, Subcommand)]
pub enum NotesCommand {
    /// List notes, newest first.
    List,
    /// Create a note.
    Create {
        /// Note title (1-200 characters after trimming).
        #[arg(long)]
        title: String,
        /// Note body (at most 10,000 characters).
        #[arg(long, default_value = "")]
        body: String,
    },
    /// Show one note by id.
    Get {
        /// Note id.
        id: i64,
    },
    /// Replace a note's title and body.
    Update {
        /// Note id.
        id: i64,
        /// New title (1-200 characters after trimming).
        #[arg(long)]
        title: String,
        /// New body (at most 10,000 characters).
        #[arg(long, default_value = "")]
        body: String,
    },
    /// Delete a note by id.
    Delete {
        /// Note id.
        id: i64,
    },
}

/// Migrate operations.
#[derive(Debug, Subcommand)]
pub enum MigrateCommand {
    /// Show applied and pending migrations without applying any.
    Status,
}

/// A CLI runtime failure. The binary prints it to stderr and
/// exits with [`CliError::exit_code`].
#[derive(Debug, Error)]
pub enum CliError {
    /// A use case failed.
    #[error(transparent)]
    Application(#[from] ApplicationError),

    /// Input violated a domain rule (for example an empty title).
    #[error(transparent)]
    Domain(#[from] DomainError),

    /// Migrations could not be applied or inspected.
    #[error("migration failed: storage unavailable")]
    Migration,

    /// Seeding was attempted where it is not allowed.
    #[error("seeding is disabled in this environment")]
    SeedRefused,
}

impl CliError {
    /// Process exit code for this failure: 1 for every runtime
    /// failure. (Usage errors exit 2 via clap before `run`.)
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        1
    }
}

/// Runs one parsed command and returns the text to print.
///
/// `allow_seed` is decided by the composition root from the
/// environment (false in production); this adapter never reads
/// the environment itself.
///
/// # Errors
///
/// Returns [`CliError`] for domain validation failures, missing
/// notes, storage failures, migration failures, and refused
/// seeding.
pub async fn run<R: NoteRepository>(
    cli: Cli,
    service: &NotesService<R>,
    migrations: &dyn MigrationRunner,
    allow_seed: bool,
) -> Result<String, CliError> {
    let actor = Actor::anonymous();
    match cli.command {
        Command::Notes { command } => run_notes(command, service, &actor).await,
        Command::Migrate { command } => run_migrate(command, migrations).await,
        Command::Seed => run_seed(service, &actor, allow_seed).await,
    }
}

/// Dispatches the notes subcommands.
async fn run_notes<R: NoteRepository>(
    command: NotesCommand,
    service: &NotesService<R>,
    actor: &Actor,
) -> Result<String, CliError> {
    match command {
        NotesCommand::List => {
            let notes = service.list_notes(actor).await?;
            if notes.is_empty() {
                Ok("no notes".to_owned())
            } else {
                Ok(notes
                    .iter()
                    .map(|note| format!("{}\t{}", note.id, note.title))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
        }
        NotesCommand::Create { title, body } => {
            let note = service
                .create_note(actor, NewNote::new(title, body)?)
                .await?;
            Ok(format_note(&note))
        }
        NotesCommand::Get { id } => {
            let note = service.get_note(actor, NoteId::new(id)?).await?;
            Ok(format_note(&note))
        }
        NotesCommand::Update { id, title, body } => {
            let note = service
                .update_note(actor, NoteId::new(id)?, NewNote::new(title, body)?)
                .await?;
            Ok(format_note(&note))
        }
        NotesCommand::Delete { id } => {
            service.delete_note(actor, NoteId::new(id)?).await?;
            Ok(format!("deleted note {id}"))
        }
    }
}

/// Applies migrations or reports their status.
async fn run_migrate(
    command: Option<MigrateCommand>,
    migrations: &dyn MigrationRunner,
) -> Result<String, CliError> {
    match command {
        None => {
            let report = migrations.run().await.map_err(|_| CliError::Migration)?;
            if report.applied.is_empty() {
                Ok("no pending migrations".to_owned())
            } else {
                Ok(report
                    .applied
                    .iter()
                    .map(|migration| format!("applied {migration}"))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
        }
        Some(MigrateCommand::Status) => {
            let status = migrations.status().await.map_err(|_| CliError::Migration)?;
            let mut lines: Vec<String> = status
                .applied
                .iter()
                .map(|migration| format!("applied {migration}"))
                .collect();
            lines.extend(
                status
                    .pending
                    .iter()
                    .map(|migration| format!("pending {migration}")),
            );
            if lines.is_empty() {
                lines.push("no migrations".to_owned());
            }
            Ok(lines.join("\n"))
        }
    }
}

/// Inserts sample notes when allowed and the table is empty.
async fn run_seed<R: NoteRepository>(
    service: &NotesService<R>,
    actor: &Actor,
    allow_seed: bool,
) -> Result<String, CliError> {
    if !allow_seed {
        return Err(CliError::SeedRefused);
    }
    if !service.list_notes(actor).await?.is_empty() {
        return Ok("seed skipped: notes already exist".to_owned());
    }
    let samples = [
        (
            "Welcome",
            "This is a seeded example note. Delete it freely.",
        ),
        (
            "How this template works",
            "Notes flow domain -> application -> adapters. \
             Replace this slice with your own feature.",
        ),
    ];
    for (title, body) in samples {
        service
            .create_note(actor, NewNote::new(title, body)?)
            .await?;
    }
    Ok(format!("seeded {} notes", samples.len()))
}

/// Renders one note for terminal output.
fn format_note(note: &Note) -> String {
    format!(
        "id: {}\ntitle: {}\nbody: {}\ncreated_at_unix: {}\nupdated_at_unix: {}",
        note.id, note.title, note.body, note.created_at_unix, note.updated_at_unix
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use application::{MigrationReport, MigrationStatus, RepositoryError};
    use async_trait::async_trait;

    use super::*;

    #[test]
    fn parses_notes_create() {
        let cli = Cli::try_parse_from(["cli", "notes", "create", "--title", "Hi"]).unwrap();
        match cli.command {
            Command::Notes {
                command: NotesCommand::Create { title, body },
            } => {
                assert_eq!(title, "Hi");
                assert_eq!(body, "");
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn parses_migrate_and_migrate_status() {
        let cli = Cli::try_parse_from(["cli", "migrate"]).unwrap();
        assert!(matches!(cli.command, Command::Migrate { command: None }));

        let cli = Cli::try_parse_from(["cli", "migrate", "status"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Migrate {
                command: Some(MigrateCommand::Status)
            }
        ));
    }

    #[test]
    fn parses_seed_and_notes_get() {
        assert!(matches!(
            Cli::try_parse_from(["cli", "seed"]).unwrap().command,
            Command::Seed
        ));
        let cli = Cli::try_parse_from(["cli", "notes", "get", "42"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Notes {
                command: NotesCommand::Get { id: 42 }
            }
        ));
    }

    /// Minimal in-memory fake repository for CLI behaviour tests.
    #[derive(Debug, Default)]
    struct FakeRepository {
        notes: Mutex<Vec<Note>>,
    }

    #[async_trait]
    impl NoteRepository for FakeRepository {
        async fn create(&self, input: NewNote) -> Result<Note, RepositoryError> {
            let mut notes = self.notes.lock().unwrap();
            let id = i64::try_from(notes.len()).unwrap() + 1;
            let note = Note {
                id: NoteId::new(id).unwrap(),
                title: input.title,
                body: input.body,
                created_at_unix: 1_700_000_000,
                updated_at_unix: 1_700_000_000,
            };
            notes.push(note.clone());
            Ok(note)
        }

        async fn list(&self) -> Result<Vec<Note>, RepositoryError> {
            Ok(self.notes.lock().unwrap().clone())
        }

        async fn get(&self, id: NoteId) -> Result<Option<Note>, RepositoryError> {
            Ok(self
                .notes
                .lock()
                .unwrap()
                .iter()
                .find(|note| note.id == id)
                .cloned())
        }

        async fn update(&self, id: NoteId, input: NewNote) -> Result<Note, RepositoryError> {
            let mut notes = self.notes.lock().unwrap();
            let note = notes
                .iter_mut()
                .find(|note| note.id == id)
                .ok_or(RepositoryError::NotFound)?;
            note.title = input.title;
            note.body = input.body;
            Ok(note.clone())
        }

        async fn delete(&self, id: NoteId) -> Result<bool, RepositoryError> {
            let mut notes = self.notes.lock().unwrap();
            let before = notes.len();
            notes.retain(|note| note.id != id);
            Ok(notes.len() != before)
        }
    }

    /// Fake migrator with one pending migration that applies once.
    #[derive(Debug, Default)]
    struct FakeMigrator {
        applied: Mutex<bool>,
    }

    #[async_trait]
    impl MigrationRunner for FakeMigrator {
        async fn run(&self) -> Result<MigrationReport, RepositoryError> {
            let mut applied = self.applied.lock().unwrap();
            if *applied {
                Ok(MigrationReport::default())
            } else {
                *applied = true;
                Ok(MigrationReport {
                    applied: vec!["20261231050000_create_notes".to_owned()],
                })
            }
        }

        async fn status(&self) -> Result<MigrationStatus, RepositoryError> {
            if *self.applied.lock().unwrap() {
                Ok(MigrationStatus {
                    applied: vec!["20261231050000_create_notes".to_owned()],
                    pending: Vec::new(),
                })
            } else {
                Ok(MigrationStatus {
                    applied: Vec::new(),
                    pending: vec!["20261231050000_create_notes".to_owned()],
                })
            }
        }
    }

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(args).unwrap()
    }

    #[tokio::test]
    async fn notes_flow_through_run() {
        let service = NotesService::new(FakeRepository::default());
        let migrator = FakeMigrator::default();

        let out = run(parse(&["cli", "notes", "list"]), &service, &migrator, true)
            .await
            .unwrap();
        assert_eq!(out, "no notes");

        let out = run(
            parse(&[
                "cli", "notes", "create", "--title", "Hello", "--body", "World",
            ]),
            &service,
            &migrator,
            true,
        )
        .await
        .unwrap();
        assert!(out.contains("title: Hello"), "{out}");

        let out = run(parse(&["cli", "notes", "list"]), &service, &migrator, true)
            .await
            .unwrap();
        assert_eq!(out, "1\tHello");

        let out = run(
            parse(&["cli", "notes", "delete", "1"]),
            &service,
            &migrator,
            true,
        )
        .await
        .unwrap();
        assert_eq!(out, "deleted note 1");
    }

    #[tokio::test]
    async fn migrate_reports_applied_then_nothing_pending() {
        let service = NotesService::new(FakeRepository::default());
        let migrator = FakeMigrator::default();

        let out = run(
            parse(&["cli", "migrate", "status"]),
            &service,
            &migrator,
            true,
        )
        .await
        .unwrap();
        assert_eq!(out, "pending 20261231050000_create_notes");

        let out = run(parse(&["cli", "migrate"]), &service, &migrator, true)
            .await
            .unwrap();
        assert_eq!(out, "applied 20261231050000_create_notes");

        let out = run(parse(&["cli", "migrate"]), &service, &migrator, true)
            .await
            .unwrap();
        assert_eq!(out, "no pending migrations");
    }

    #[tokio::test]
    async fn seed_refuses_when_not_allowed() {
        let service = NotesService::new(FakeRepository::default());
        let migrator = FakeMigrator::default();
        let err = run(parse(&["cli", "seed"]), &service, &migrator, false)
            .await
            .unwrap_err();
        assert!(matches!(err, CliError::SeedRefused));
        assert_eq!(err.exit_code(), 1);
    }

    #[tokio::test]
    async fn seed_inserts_once_then_skips() {
        let service = NotesService::new(FakeRepository::default());
        let migrator = FakeMigrator::default();
        let out = run(parse(&["cli", "seed"]), &service, &migrator, true)
            .await
            .unwrap();
        assert_eq!(out, "seeded 2 notes");
        let out = run(parse(&["cli", "seed"]), &service, &migrator, true)
            .await
            .unwrap();
        assert_eq!(out, "seed skipped: notes already exist");
    }

    #[tokio::test]
    async fn invalid_title_is_a_domain_error() {
        let service = NotesService::new(FakeRepository::default());
        let migrator = FakeMigrator::default();
        let err = run(
            parse(&["cli", "notes", "create", "--title", "   "]),
            &service,
            &migrator,
            true,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, CliError::Domain(DomainError::TitleEmpty)));
    }
}
