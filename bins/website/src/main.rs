//! Website binary: the composition root.
//!
//! Wiring only: load configuration, open the selected database
//! adapter, build the application service, and serve the HTTP
//! router with graceful shutdown. All behaviour lives in the
//! crates; this file decides which implementations meet.
//!
//! Exit codes: 2 for invalid configuration (every problem listed
//! on stderr), 1 for other startup/runtime failures, 0 on clean
//! shutdown. The server never migrates on startup; `/ready`
//! reports not-ready while migrations are pending.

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
use application::{NoteRepository, NotesService, ReadinessCheck};
use config::{AppConfig, DatabaseConfig, PublicConfig};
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

/// Initialises structured JSON logging to stdout, filtered by the
/// configured level. Secrets never reach the logs: configuration
/// values are not logged, and secret types redact themselves.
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
    let public_config = app_config.public.clone();

    // Keep one database arm per project and delete the other
    // adapter (see README removal checklists).
    match &app_config.database {
        DatabaseConfig::Sqlite { path } => {
            let repository = SqliteNoteRepository::connect(path)
                .await
                .context("could not open SQLite database")?;
            let readiness: Arc<dyn ReadinessCheck> = Arc::new(repository.migrator());
            serve(bind_addr, repository, public_config, readiness).await
        }
        DatabaseConfig::Postgres { url } => {
            let repository = PostgresNoteRepository::connect(url.expose())
                .await
                .context("could not connect to PostgreSQL")?;
            let readiness: Arc<dyn ReadinessCheck> = Arc::new(repository.migrator());
            serve(bind_addr, repository, public_config, readiness).await
        }
    }
}

/// Builds the router over `repository` and serves it on
/// `bind_addr` until Ctrl-C or SIGTERM.
async fn serve<R: NoteRepository + 'static>(
    bind_addr: std::net::SocketAddr,
    repository: R,
    public_config: PublicConfig,
    readiness: Arc<dyn ReadinessCheck>,
) -> anyhow::Result<()> {
    let service = Arc::new(NotesService::new(repository));
    let router = incoming_http_axum::router(service, public_config, readiness);
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .with_context(|| format!("could not bind {bind_addr}"))?;
    tracing::info!(%bind_addr, "listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("HTTP server failed")
}

/// Resolves on Ctrl-C or (on Unix) SIGTERM, so platforms that
/// stop containers with SIGTERM get a clean drain.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "could not listen for Ctrl-C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "could not listen for SIGTERM");
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received, draining connections");
}
