---
title: 0011. Port and repository error types are owned by domain
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0011. Port and repository error types are owned by domain

## Context

Moving port/repository traits into domain (ADR 0010) forces the error
question: an error type is part of a trait's signature, so it must be
owned by the trait's crate or one below it. Traits in domain with
errors in application would be a Cargo cycle. Research:
`docs/research/port-error-ownership.md`.

## Decision

Three error vocabularies, kept separate:

1. **Invariant errors** (`domain/errors/`) — business rules only,
   returned by entities/value objects, never by repositories.
2. **Port-contract errors** — beside their traits in `domain/ports/`
   and `domain/repositories/`. Repository vocabulary:
   `AlreadyExists`, `Conflict`, `MissingReference`, `NotFound`
   (must-exist writes only; `find_*` returns `Option`),
   `Unavailable { retryable }`, `UnknownOutcome`, `Corrupt`,
   `Unexpected`. Adapters translate every Relora/driver error into
   this vocabulary; no driver type, SQLSTATE or constraint name
   crosses the port as a type.
3. **`AppError`** (`application`) — what use cases return; adds context
   (entity, field, id), converts `None` to not-found, and is the only
   error driving adapters match on.

Supporting rules: adapters map errors with free functions (orphan
rule); the HTTP adapter owns its local problem type; no
`#[non_exhaustive]` on workspace-internal errors (exhaustiveness is
the point inside a workspace); `thiserror` in domain is acceptable.

## Considered options

- Errors in application, traits in domain: impossible without a cycle
  or associated-type/`Box<dyn Error>` workarounds that cost more.
- One mega-`DomainError` merging invariants and port failures:
  rejected; callers could no longer tell "invalid" from "unavailable".
- Adapter-defined error vocabulary: rejected; inverts the inversion.

## Consequences

- Domain names infrastructure *failure shapes* (unavailable, corrupt)
  without naming any technology. That is the honest price of owning
  the contract.
- Confirmation: error-mapping tests pin adapter → port error and
  `AppError` → problem+json/CLI exit code; `just check-architecture`
  keeps driver crates out of domain/application.
