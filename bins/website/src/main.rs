//! Website binary: the composition root.
//!
//! Wiring only — config, tracing, runtime, and calling the
//! HTTP adapter's `serve` function. No Axum types appear
//! here; all behaviour lives in the crates, and this file
//! only decides which implementations meet. Adapters receive
//! typed values, never the config crate.
//!
//! Exit codes: 2 for invalid configuration (every problem
//! listed on stderr), 1 for other startup/runtime failures,
//! 0 on clean shutdown. The server never migrates on
//! startup; `/ready` reports not-ready while migrations are
//! pending.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use std::sync::Arc;

use anyhow::Context as _;
use application::{NotesUseCases, ReadinessCheck};
use config::{AppConfig, DatabaseConfig};
use incoming_http_axum::PublicConfig;
use outgoing_postgres_relora::PostgresNoteRepository;
use outgoing_sqlite_relora::SqliteNoteRepository;

#[tokio::main]
async fn main() {
    config::load_dotenv();
    let app_config = match AppConfig::from_env() {
        Ok(app_config) => app_config,
        Err(error) => {
            // Clean exit with every problem listed (rule 7).
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    init_tracing(&app_config.log_level);

    if let Err(error) = run(app_config).await {
        tracing::error!(error = %error, "website failed");
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

/// Initialises structured JSON logging to stdout, filtered by
/// the configured level. Secrets never reach the logs:
/// configuration values are not logged, and secret types
/// redact themselves.
fn init_tracing(log_level: &str) {
    let filter = tracing_subscriber::EnvFilter::try_new(log_level)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();
}

/// Opens the selected adapter and serves until shutdown.
async fn run(app_config: AppConfig) -> anyhow::Result<()> {
    let bind_addr = app_config.bind_addr;
    // Map the allowlisted public configuration into the HTTP
    // adapter's typed values; the adapter never sees `config`.
    let public_config = PublicConfig::new(
        app_config.public.app_name.clone(),
        app_config.public.environment.clone(),
    );

    // Keep one database arm per project and delete the other
    // adapter (see README removal checklists).
    match &app_config.database {
        DatabaseConfig::Sqlite { path } => {
            let repository = SqliteNoteRepository::connect(path)
                .await
                .context("could not open SQLite database")?;
            let readiness: Arc<dyn ReadinessCheck> = Arc::new(repository.migrator());
            let use_cases = Arc::new(NotesUseCases::new(repository));
            incoming_http_axum::serve(bind_addr, use_cases, public_config, readiness)
                .await
                .context("HTTP server failed")
        }
        DatabaseConfig::Postgres { url } => {
            let repository = PostgresNoteRepository::connect(url.expose())
                .await
                .context("could not connect to PostgreSQL")?;
            let readiness: Arc<dyn ReadinessCheck> = Arc::new(repository.migrator());
            let use_cases = Arc::new(NotesUseCases::new(repository));
            incoming_http_axum::serve(bind_addr, use_cases, public_config, readiness)
                .await
                .context("HTTP server failed")
        }
    }
}
