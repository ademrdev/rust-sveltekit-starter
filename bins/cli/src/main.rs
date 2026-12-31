//! CLI binary: the composition root for operator commands.
//!
//! Wiring only — config, runtime, and calling the CLI
//! adapter's `parse_args`/`run` functions. No clap types
//! appear here. This binary is how migrations and seeding
//! happen in a deployed environment: explicitly, never
//! automatically.
//!
//! Exit codes: 0 success, 1 runtime failure, 2 usage error
//! (clap) or invalid configuration (every problem listed).

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use anyhow::Context as _;
use application::{MigrationRunner, NotesUseCases};
use config::{AppConfig, DatabaseConfig};
use domain::NoteRepository;
use incoming_cli_clap::Cli;
use outgoing_postgres_relora::PostgresNoteRepository;
use outgoing_sqlite_relora::SqliteNoteRepository;

#[tokio::main]
async fn main() {
    // Usage errors exit 2 here, before any configuration or
    // database work happens.
    let cli = incoming_cli_clap::parse_args();

    config::load_dotenv();
    let app_config = match AppConfig::from_env() {
        Ok(app_config) => app_config,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    // Seeding is a development convenience, never a
    // production act.
    let allow_seed = app_config.public.environment != "production";

    match run(cli, &app_config, allow_seed).await {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("error: {error:#}");
            std::process::exit(1);
        }
    }
}

/// Opens the selected adapter and runs the command against
/// it.
async fn run(cli: Cli, app_config: &AppConfig, allow_seed: bool) -> anyhow::Result<String> {
    // Keep one database arm per project and delete the other
    // adapter (see README removal checklists).
    match &app_config.database {
        DatabaseConfig::Sqlite { path } => {
            let repository = SqliteNoteRepository::connect(path)
                .await
                .context("could not open SQLite database")?;
            let migrator = repository.migrator();
            run_with(cli, repository, &migrator, allow_seed).await
        }
        DatabaseConfig::Postgres { url } => {
            let repository = PostgresNoteRepository::connect(url.expose())
                .await
                .context("could not connect to PostgreSQL")?;
            let migrator = repository.migrator();
            run_with(cli, repository, &migrator, allow_seed).await
        }
    }
}

/// Runs the command over wired use cases and a migrator,
/// mapping the CLI adapter's typed error into the binary's
/// `anyhow` boundary while preserving its message.
async fn run_with<R: NoteRepository>(
    cli: Cli,
    repository: R,
    migrator: &dyn MigrationRunner,
    allow_seed: bool,
) -> anyhow::Result<String> {
    let use_cases = NotesUseCases::new(repository);
    incoming_cli_clap::run(cli, &use_cases, migrator, allow_seed)
        .await
        .map_err(anyhow::Error::from)
}
