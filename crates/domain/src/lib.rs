//! Pure domain types and rules for the example notes slice.
//!
//! # Purpose
//!
//! The innermost hexagon layer: validated value objects
//! ([`NoteId`], [`NoteTitle`], [`NoteBody`]), the [`Note`] entity,
//! the [`NewNote`] input shape, and [`DomainError`]. If a value of
//! one of these types exists, it satisfies the domain rules; there
//! is no way to construct an invalid one through the public API.
//!
//! # Boundaries
//!
//! This crate depends on nothing but `thiserror`. No database, HTTP,
//! configuration, serialisation or ORM types appear here, and it
//! performs no I/O. Timestamps are plain Unix seconds so the domain
//! needs no date/time library; adapters convert at their boundary.
//!
//! # Removal
//!
//! The notes types are a removable example vertical slice. Replace
//! them with your own domain types; keep the crate dependency-free.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod error;
mod note;

pub use error::DomainError;
pub use note::{NewNote, Note, NoteBody, NoteId, NoteTitle};
