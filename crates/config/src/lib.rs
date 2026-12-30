//! Environment-variable configuration, loaded into typed structs.
//!
//! # Purpose
//!
//! [`AppConfig::from_env`] is the single place the process reads
//! its environment. It validates everything up front and reports
//! **all** problems at once ([`ConfigError`]), so a misconfigured
//! deployment fails fast with a complete list instead of one
//! surprise at a time. Safe defaults exist for local development
//! only (bind `127.0.0.1:3000`, SQLite file); secrets and
//! production values have no defaults.
//!
//! Variables use an `APP_` prefix, except `DATABASE_URL` and
//! `PORT`, which follow ecosystem/platform convention. See
//! `.env.example` for the documented list.
//!
//! # Boundaries
//!
//! Only the binaries (composition roots) use this crate. Domain
//! and application never read the environment; adapters receive
//! typed settings from the binary. Secrets are wrapped in
//! [`SecretString`], whose `Debug` is redacted, and the only
//! configuration exposed over HTTP is the allowlisted
//! [`PublicConfig`] — never this struct serialised wholesale.
//!
//! # Removal
//!
//! Not part of the notes example. Keep it; extend [`AppConfig`]
//! as the project grows settings. Revisit the hand-rolled loader
//! only if a project grows dozens of nested settings.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod loader;
mod secret;

use std::net::SocketAddr;

pub use loader::load_dotenv;
pub use secret::SecretString;

/// Which database backend the composition root should wire.
///
/// The template ships both adapters as examples; a real project
/// keeps one and deletes the other (see README removal
/// checklists), after which this enum collapses to the survivor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseConfig {
    /// SQLite file database (the template default: no external
    /// service needed to run).
    Sqlite {
        /// Path to the database file. Parent directories are
        /// created on connect by the adapter.
        path: String,
    },
    /// PostgreSQL database.
    Postgres {
        /// Connection string. A secret: never logged, redacted in
        /// `Debug` output.
        url: SecretString,
    },
}

/// Configuration that is safe to expose to the browser.
///
/// Served by `GET /api/config` because a static frontend build
/// cannot know per-deployment values. Allowlisted by construction:
/// adding a field here is a deliberate decision to publish it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicConfig {
    /// Public application name (`APP_NAME`).
    pub app_name: String,
    /// Environment name (`APP_ENV`), for example `development` or
    /// `production`.
    pub environment: String,
}

/// Fully validated application configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    /// Address the website binary binds to (`APP_BIND_ADDR`,
    /// with `PORT` overriding the port part when set).
    pub bind_addr: SocketAddr,
    /// Database backend selection and its settings.
    pub database: DatabaseConfig,
    /// Log level name (`APP_LOG_LEVEL`): one of `trace`, `debug`,
    /// `info`, `warn`, `error`, `off`.
    pub log_level: String,
    /// The allowlisted public subset.
    pub public: PublicConfig,
}

/// Configuration was invalid. Carries every problem found, so the
/// operator can fix them all in one pass.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid configuration:\n{}", format_problems(.problems))]
pub struct ConfigError {
    /// One human-readable problem per entry, each naming the
    /// offending variable.
    pub problems: Vec<String>,
}

/// Renders the problem list as indented bullet lines.
fn format_problems(problems: &[String]) -> String {
    problems
        .iter()
        .map(|problem| format!("  - {problem}"))
        .collect::<Vec<_>>()
        .join("\n")
}
