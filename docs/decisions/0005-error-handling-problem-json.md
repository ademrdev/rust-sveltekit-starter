---
title: 0005. Typed errors inside, problem+json at the boundary
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0005. Typed errors inside, problem+json at the boundary

> **Amended by** [ADR 0011](0011-port-error-ownership.md): port/repository
> error types are owned by domain beside their traits, not by
> application. The boundary shape (problem+json, CLI exit codes) stands.


## Context

Ad-hoc error handling produces leaked internals in API responses, unstable
error shapes clients cannot program against, double-logged errors, and
driver error types coupling the core to infrastructure. `anyhow` everywhere
erases the distinctions callers need; stringly errors erase everything.

## Decision

Typed errors inside, context at the edge:

- Domain, application and adapter crates define error enums with
  `thiserror`; `anyhow` appears only in the binaries at the composition
  root.
- Errors respect the hexagon: domain errors are pure; application ports
  define their own error types; outgoing adapters map Relora/database
  errors into port errors. Driver types never leak inwards.
- One HTTP error shape: RFC 9457 `application/problem+json` (type, title,
  status, detail) plus a stable machine-readable `code` and the correlation
  ID. Validation failures carry a field-error list. Internal errors return
  a generic 500 with no detail leaked; the real error chain is logged once
  at the boundary with the correlation ID.
- CLI: human-readable message on stderr, exit codes 0 (success), 1 (runtime
  failure), 2 (usage error). No stack traces, no panics.
- Tests pin the mapping: each application error to its status, code and
  serialised shape.

## Consequences

- Clients branch on `code`, humans read `detail`, operators follow the
  correlation ID into the logs. The shape is a contract; changing a `code`
  is a breaking change.
- Mapping code at every boundary. Accepted: that is the hexagon working as
  intended, and the tests keep the mappings honest.
