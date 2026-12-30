//! The hand-rolled environment loader.
//!
//! No config files, no merging layers: deployment targets inject
//! environment variables natively, and a small explicit loader is
//! easier to audit than a framework. Every variable is validated
//! and every problem collected before returning.

use std::collections::HashMap;
use std::net::SocketAddr;

use crate::{AppConfig, ConfigError, DatabaseConfig, PublicConfig, SecretString};

/// Loads a local `.env` file into the process environment, if one
/// exists. Local-development convenience only; a missing file is
/// normal in production and is ignored.
pub fn load_dotenv() {
    // dotenvy reports an error for a missing file; that is the
    // expected production case, not a failure.
    let _ = dotenvy::dotenv();
}

/// Accepted `APP_LOG_LEVEL` values (tracing level names).
const LOG_LEVELS: [&str; 6] = ["trace", "debug", "info", "warn", "error", "off"];

impl AppConfig {
    /// Loads configuration from the process environment.
    ///
    /// Call [`load_dotenv`] first in local development.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] listing every invalid or missing
    /// variable at once.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_map(&std::env::vars().collect())
    }

    /// Loads configuration from an explicit map. This is the
    /// testable core of [`AppConfig::from_env`]: tests construct
    /// maps directly instead of mutating process environment.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] listing every invalid or missing
    /// variable at once.
    pub fn from_map(vars: &HashMap<String, String>) -> Result<Self, ConfigError> {
        let mut problems: Vec<String> = Vec::new();

        let bind_addr = parse_bind_addr(vars, &mut problems);
        let database = parse_database(vars, &mut problems);
        let log_level = parse_log_level(vars, &mut problems);
        let public = parse_public(vars);

        if problems.is_empty() {
            // Each parser only returns `None` after recording a
            // problem, so reaching here means all values exist.
            // The fallbacks keep this panic-free regardless.
            Ok(Self {
                bind_addr: bind_addr.unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 3000))),
                database: database.unwrap_or(DatabaseConfig::Sqlite {
                    path: "data/app.db".to_owned(),
                }),
                log_level: log_level.unwrap_or_else(|| "info".to_owned()),
                public,
            })
        } else {
            Err(ConfigError { problems })
        }
    }
}

/// Returns a variable's trimmed value, treating empty as unset.
fn get<'a>(vars: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    vars.get(name)
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
}

/// Parses `APP_BIND_ADDR` (default `127.0.0.1:3000`), with `PORT`
/// overriding the port part when set.
fn parse_bind_addr(
    vars: &HashMap<String, String>,
    problems: &mut Vec<String>,
) -> Option<SocketAddr> {
    let raw = get(vars, "APP_BIND_ADDR").unwrap_or("127.0.0.1:3000");
    let mut addr = raw.parse::<SocketAddr>().ok();
    if addr.is_none() {
        problems.push(format!(
            "APP_BIND_ADDR must be a socket address like 127.0.0.1:3000, got {raw:?}"
        ));
    }

    if let Some(port_raw) = get(vars, "PORT") {
        match port_raw.parse::<u16>() {
            Ok(port) => {
                if let Some(addr) = addr.as_mut() {
                    addr.set_port(port);
                }
            }
            Err(_) => problems.push(format!(
                "PORT must be a port number between 0 and 65535, got {port_raw:?}"
            )),
        }
    }
    addr
}

/// Parses `APP_DATABASE_KIND` and the selected backend's settings.
fn parse_database(
    vars: &HashMap<String, String>,
    problems: &mut Vec<String>,
) -> Option<DatabaseConfig> {
    match get(vars, "APP_DATABASE_KIND")
        .unwrap_or("sqlite")
        .to_ascii_lowercase()
        .as_str()
    {
        "sqlite" => Some(DatabaseConfig::Sqlite {
            path: get(vars, "APP_SQLITE_PATH")
                .unwrap_or("data/app.db")
                .to_owned(),
        }),
        "postgres" => match get(vars, "DATABASE_URL") {
            Some(url) if url.starts_with("postgres://") || url.starts_with("postgresql://") => {
                Some(DatabaseConfig::Postgres {
                    url: SecretString::new(url),
                })
            }
            Some(_) => {
                problems.push(
                    "DATABASE_URL must be a postgres:// or postgresql:// connection string"
                        .to_owned(),
                );
                None
            }
            None => {
                problems
                    .push("DATABASE_URL is required when APP_DATABASE_KIND=postgres".to_owned());
                None
            }
        },
        other => {
            problems.push(format!(
                "APP_DATABASE_KIND must be \"sqlite\" or \"postgres\", got {other:?}"
            ));
            None
        }
    }
}

/// Parses `APP_LOG_LEVEL` (default `info`).
fn parse_log_level(vars: &HashMap<String, String>, problems: &mut Vec<String>) -> Option<String> {
    let raw = get(vars, "APP_LOG_LEVEL")
        .unwrap_or("info")
        .to_ascii_lowercase();
    if LOG_LEVELS.contains(&raw.as_str()) {
        Some(raw)
    } else {
        problems.push(format!(
            "APP_LOG_LEVEL must be one of {}, got {raw:?}",
            LOG_LEVELS.join(", ")
        ));
        None
    }
}

/// Parses the public, allowlisted subset (`APP_NAME`, `APP_ENV`).
/// Both have safe defaults and `get` treats empty as unset, so
/// this cannot fail.
fn parse_public(vars: &HashMap<String, String>) -> PublicConfig {
    PublicConfig {
        app_name: get(vars, "APP_NAME")
            .unwrap_or("rust-sveltekit-starter")
            .to_owned(),
        environment: get(vars, "APP_ENV").unwrap_or("development").to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn defaults_run_locally_with_sqlite() {
        let config = AppConfig::from_map(&vars(&[])).unwrap();
        assert_eq!(config.bind_addr, SocketAddr::from(([127, 0, 0, 1], 3000)));
        assert_eq!(
            config.database,
            DatabaseConfig::Sqlite {
                path: "data/app.db".to_owned()
            }
        );
        assert_eq!(config.log_level, "info");
        assert_eq!(config.public.app_name, "rust-sveltekit-starter");
        assert_eq!(config.public.environment, "development");
    }

    #[test]
    fn all_problems_are_collected_at_once() {
        let err = AppConfig::from_map(&vars(&[
            ("APP_BIND_ADDR", "not-an-address"),
            ("PORT", "banana"),
            ("APP_DATABASE_KIND", "mysql"),
            ("APP_LOG_LEVEL", "shouty"),
        ]))
        .unwrap_err();
        assert_eq!(err.problems.len(), 4, "{err}");
        let rendered = err.to_string();
        for name in [
            "APP_BIND_ADDR",
            "PORT",
            "APP_DATABASE_KIND",
            "APP_LOG_LEVEL",
        ] {
            assert!(rendered.contains(name), "{rendered}");
        }
    }

    #[test]
    fn postgres_requires_database_url() {
        let err = AppConfig::from_map(&vars(&[("APP_DATABASE_KIND", "postgres")])).unwrap_err();
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("DATABASE_URL"));
    }

    #[test]
    fn postgres_url_is_secret_and_validated() {
        let config = AppConfig::from_map(&vars(&[
            ("APP_DATABASE_KIND", "postgres"),
            ("DATABASE_URL", "postgres://user:hunter2@localhost:5432/app"),
        ]))
        .unwrap();
        let debug = format!("{:?}", config.database);
        assert!(!debug.contains("hunter2"), "{debug}");
        match config.database {
            DatabaseConfig::Postgres { url } => {
                assert!(url.expose().contains("hunter2"));
            }
            DatabaseConfig::Sqlite { .. } => panic!("expected postgres"),
        }

        let err = AppConfig::from_map(&vars(&[
            ("APP_DATABASE_KIND", "postgres"),
            ("DATABASE_URL", "sqlite:app.db"),
        ]))
        .unwrap_err();
        assert!(err.problems[0].contains("DATABASE_URL"));
    }

    #[test]
    fn port_overrides_bind_addr_port() {
        let config = AppConfig::from_map(&vars(&[
            ("APP_BIND_ADDR", "0.0.0.0:3000"),
            ("PORT", "8080"),
        ]))
        .unwrap();
        assert_eq!(config.bind_addr, SocketAddr::from(([0, 0, 0, 0], 8080)));
    }

    #[test]
    fn empty_values_are_treated_as_unset() {
        let config = AppConfig::from_map(&vars(&[("APP_NAME", "  "), ("APP_ENV", "")])).unwrap();
        assert_eq!(config.public.app_name, "rust-sveltekit-starter");
        assert_eq!(config.public.environment, "development");
    }
}
