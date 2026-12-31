---
title: 0010. Business ports and repositories in domain, BoxFuture returns
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0010. Business ports and repositories in domain, BoxFuture returns

## Context

The first template version put all ports in `application` (Hombergs
style). In use, that blurred two different things — storing/retrieving
domain objects versus acting on the outside world — and left domain as
a bag of types with its contracts elsewhere. Separately, `async-trait`
hid lifetimes and allocation behind attribute magic, which made port
signatures harder to audit and IDE completion worse.

Research: `docs/research/hexagonal-architecture.md` (Cockburn requires
ports inside the hexagon, owned by the app; domain-vs-application
placement is a contested interpretation, so the template must pick one
and apply it uniformly).

## Decision

- Business ports and repositories live in `crates/domain`, split by
  shape: `domain/repositories/` (stores and retrieves domain objects —
  database, file storage, search index, cache of domain objects) and
  `domain/ports/` (acts on the outside world — email, payments,
  publishing, generation). One trait per file.
- Domain layout: `entities/ values/ events/ errors/ services/ ports/
  repositories/`, one thing per file.
- No `async-trait` anywhere. Port methods are plain functions returning
  the std-only alias exported from the domain crate root:

  ```rust
  pub type BoxFuture<'a, T> =
      std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;
  ```

  Domain stays dependency-light (`thiserror` only); adapters may use
  futures/tokio internally, never in port signatures.
- Driving side: use-case structs in `application/use_cases/` are the
  provided ports; there is no trait per use case. Testability comes
  from fake repositories/ports on the driven side.
- No `application/services/` layer initially: the use-case struct is
  the application service; domain services hold pure rules spanning
  entities. Introduce application services only when shared
  orchestration genuinely appears, via a new ADR.
- Transactions: atomic port methods first (one repository/port call =
  one transaction). Unit of Work only where a use case must write
  across repositories atomically, following
  `docs/guides/unit-of-work.md`.

## Considered options

- Ports in application (previous design): rejected — see Context.
- `futures` crate `BoxFuture`: rejected; adds a domain dependency for
  a three-line std alias.
- Native `async fn` in traits: rejected for now; not dyn-compatible
  without workarounds, and explicit `BoxFuture` keeps lifetimes visible.
- Application services layer from day one: rejected (YAGNI).

## Consequences

- Adapters depend on domain (traits) and application (use cases,
  operational ports); the failure mode to guard is driving adapters
  calling domain services directly and skipping use-case
  orchestration/authorisation — placement rules in `AGENTS.md` and
  `just check-architecture` guard the dependency direction.
- Slightly more boilerplate per port method. Accepted deliberately:
  cleaner to audit, no hidden lifetimes.
- Confirmation: `just check-architecture` bans `async-trait` in code
  and manifests and enforces the dependency allowlist in CI.
