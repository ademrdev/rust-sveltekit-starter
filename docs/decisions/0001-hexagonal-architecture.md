---
title: 0001. Hexagonal architecture
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0001. Hexagonal architecture

> **Amended by** [ADR 0010](0010-ports-in-domain-boxfuture.md) (business
> ports/repositories move from application to domain), [ADR 0012](0012-operational-ports-in-application.md)
> (operational ports, config and binary boundaries) and
> [ADR 0013](0013-adapter-web-docker-structure.md) (adapter/web/docker
> structure). The dependency-direction decision below still stands.


## Context

Projects built from this template mix domain logic with transports (HTTP,
CLI) and infrastructure (databases, later SMTP/S3/gRPC). When those concerns
entangle, components cannot be tested in isolation or replaced without
rewriting the core, and the same use case ends up implemented once per
transport.

## Decision

Hexagonal (ports-and-adapters) architecture:

- `crates/domain` — pure domain types and rules, no I/O or framework deps.
- `crates/application` — use cases and ports (traits); depends on domain
  only. Commands carry an explicit actor identity.
- `crates/infrastructure/incoming/<name>` and `.../outgoing/<name>` —
  adapters, named capability-implementation (`http-axum`, `cli-clap`,
  `sqlite-relora`, `postgres-relora`) with the direction kept in the package
  name (`incoming-http-axum`).
- `bins/<name>` — thin composition roots (`website`, `cli`) that wire config
  and adapters together. Only binaries read the environment.
- All dependency versions defined once in the root `Cargo.toml`.

KISS disciplines the architecture itself: no port, adapter or crate unless it
earns its place through testing, isolation or replaceability.

## Consequences

- The application core is transport-independent; HTTP and CLI expose the
  same use cases, and a new transport is a new incoming adapter, not a
  rewrite.
- Adapters are replaceable side by side during a migration (the naming
  pattern exists for this).
- More crates and mapping code than a flat layout. Accepted: the mapping is
  where boundary validation and error translation belong anyway.
- Domain and application tests run without a database or server.
