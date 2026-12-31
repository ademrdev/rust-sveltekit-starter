---
title: Unit of Work: the sanctioned pattern when atomic ports are not enough
kind: guide
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Unit of Work: the sanctioned pattern when atomic ports are not enough

Default rule (ADR [0010](../decisions/0010-ports-in-domain-boxfuture.md)):
**atomic port methods first** — one repository/port call is one
transaction, opened and committed inside the adapter. Most use cases
need nothing more: design the repository method around the aggregate
(`save(order)` writes the order and its lines in one transaction).

Reach for a Unit of Work only when a use case must write across
**multiple repositories atomically** (for example: create an order and
reserve stock, where partial success is a business error). Do not
invent a more complex mechanism, and never thread driver transaction
types (`relora` handles, connections) through port signatures — that
leaks infrastructure into the core and breaks adapter swapping.

## The pattern

Define a UoW port in domain beside the repositories it coordinates.
The port exposes the repositories bound to one transaction through a
closure; the adapter owns begin/commit/rollback:

```rust
// crates/domain/src/ports/unit_of_work.rs
use crate::repositories::{NoteRepository, TagRepository};
use crate::{BoxFuture, RepositoryError};

/// Runs a closure with repositories bound to a single transaction.
/// Commits when the closure returns Ok, rolls back on Err.
pub trait UnitOfWork: Send + Sync {
    fn run<'a, T, F>(&'a self, work: F) -> BoxFuture<'a, Result<T, RepositoryError>>
    where
        T: Send + 'a,
        F: FnOnce(&dyn NoteRepository, &dyn TagRepository)
                -> BoxFuture<'a, Result<T, RepositoryError>>
            + Send
            + 'a;
}
```

The use case stays declarative — it states *what* must be atomic, the
adapter decides *how*:

```rust
// crates/application/src/use_cases/create_note_with_tags.rs
let note = self
    .unit_of_work
    .run(|notes, tags| {
        Box::pin(async move {
            let note = notes.create(new_note).await?;
            tags.attach(note.id, &tag_ids).await?;
            Ok(note)
        })
    })
    .await?;
```

The outgoing adapter implements `UnitOfWork` by beginning a Relora
transaction, constructing its repository implementations over that
transaction handle, running the closure, then committing or rolling
back. Repository implementations therefore need a constructor that
accepts either a pool or a transaction handle — keep that constructor
private to the adapter.

## Rules

- One UoW port per bounded context/adapter pair, not a generic
  framework. If only one repository is involved, use an atomic method.
- The closure receives repository *traits*, never driver types.
- No nested `run` calls; compose inside one closure instead.
- External side effects (email, payments) never happen inside the
  transaction: write an outbox row in the same transaction and publish
  after commit, or accept and document the weaker guarantee.
- Test with the conformance suite style: a fake UoW that runs the
  closure over in-memory repositories and records commit/rollback,
  plus an adapter test proving rollback leaves no partial writes.

## Why not the alternatives

- **Transaction handle in port signatures**: leaks the driver, breaks
  the SQLite/PostgreSQL swap, fails `just check-architecture` spirit.
- **UoW as the default for every use case**: ceremony without benefit;
  atomic methods are simpler and cover the common case (KISS/YAGNI).
- **Two-phase commit / sagas**: only when a real cross-system atomicity
  requirement appears, and then via ADR, not by default.
