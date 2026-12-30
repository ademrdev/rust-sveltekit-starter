//! Use cases and ports: the application core of the hexagon.
//!
//! # Purpose
//!
//! [`NotesService`] implements the example notes use cases once, for
//! every transport. It talks to the outside world only through the
//! ports defined here: [`NoteRepository`] (storage),
//! [`MigrationRunner`] (explicit schema migrations) and
//! [`ReadinessCheck`] (whether the service may take traffic).
//! Incoming adapters (HTTP, CLI) call the service; outgoing
//! adapters (SQLite, PostgreSQL) implement the ports.
//!
//! Every command carries an explicit [`Actor`]. The template ships
//! no authentication system, but the seam is real: when a project
//! adds auth, the incoming adapter resolves the actor and the
//! service can authorise against it without signature changes.
//!
//! # Boundaries
//!
//! Depends on `domain` only (plus `thiserror`/`async-trait`).
//! Ports define their own error type ([`RepositoryError`]) with no
//! driver detail, so database errors never leak inwards; adapters
//! map their errors into it. This crate reads no environment
//! variables and performs no I/O of its own.
//!
//! # Removal
//!
//! The notes service and ports are a removable example slice.
//! Replace them with your own use cases; keep ports only where
//! they earn their place through testing, isolation or
//! replaceability (rule 1, KISS).

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod actor;
mod error;
mod ports;
mod service;

pub use actor::Actor;
pub use error::{ApplicationError, RepositoryError};
pub use ports::{
    MigrationReport, MigrationRunner, MigrationStatus, NoteRepository, ReadinessCheck,
};
pub use service::NotesService;
