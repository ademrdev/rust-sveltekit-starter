---
title: 0012. Operational ports in application; config and binaries are wiring only
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0012. Operational ports in application; config and binaries are wiring only

## Context

Migration running and readiness checking are infrastructure concerns,
not business ports: they name schema state, not domain objects.
Putting them in domain would pollute the business contract; the first
template version also let the HTTP adapter depend on `config` and let
binaries name axum/clap types directly, blurring the composition root.

## Decision

- **Operational ports live in `application`** (migration runner,
  readiness/health checks) as the one documented exception to
  "business ports in domain" (ADR 0010). Rule of thumb: if the trait
  mentions domain objects, it belongs in domain; if it mentions
  operating the system, it belongs in application.
- **Actor/principal type lives in `application`**, passed explicitly
  to use cases. Auth mechanism stays in adapters; a domain `User`
  entity is separate if/when it exists.
- **Config is read only in `bins/`**, via `crates/config`, and passed
  to adapters as typed values. The HTTP adapter does not depend on
  the config crate.
- **Binaries are wiring only**: config + tracing + runtime, calling
  adapter serve/run functions. No axum/clap types in `bins/`, no
  business logic.

## Considered options

- Operational ports in domain for uniformity: rejected; uniformity
  that names schema state in the business contract is false economy.
- Accepting config-in-adapter / framework types in bins: rejected;
  it made the composition root un-auditable and tests construct
  process state instead of values.

## Consequences

- One exception to remember, written here and in `AGENTS.md`.
- Confirmation: `just check-architecture` enforces no `config`
  dependency in adapters and no axum/clap in bins.
