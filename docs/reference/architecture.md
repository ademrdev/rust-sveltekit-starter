---
title: Architecture reference: crate map and dependency rules
kind: reference
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Architecture reference: crate map and dependency rules

Hexagonal architecture: dependencies point inwards, the core knows
nothing about transports, databases or the environment. This page is
the map; `AGENTS.md` is the rulebook and
`scripts/check-architecture.py` is the enforcement.

## Crate map

| Path | Package | Role |
| --- | --- | --- |
| `crates/domain` | `domain` | Entities, values, events, invariant errors, domain services, business ports + repositories (traits returning `BoxFuture`, error types beside traits). Only dependency: `thiserror`. |
| `crates/application` | `application` | Use cases (driving ports), DTOs, actor type, operational ports (migration/readiness), `AppError`. Depends on domain + `thiserror`. |
| `crates/config` | `config` | Env vars → typed structs, validated at startup. Used only by binaries. |
| `crates/infrastructure/outgoing/conformance` | `outgoing-conformance` | Test-support: shared repository conformance suite run by both Relora adapters (dev-dependency). Depends on domain only; never on a concrete adapter. |
| `crates/infrastructure/incoming/http-axum` | `incoming-http-axum` | Axum routes (`routes/<resource>/`), middlewares, boundary DTOs (ts-rs source), problem+json, rust-embed static serving behind `embed-web`. |
| `crates/infrastructure/incoming/cli-clap` | `incoming-cli-clap` | Clap commands over the same use cases; exit codes 0/1/2. |
| `crates/infrastructure/outgoing/sqlite-relora` | `outgoing-sqlite-relora` | SQLite repository, private records, migrations. Default wiring. |
| `crates/infrastructure/outgoing/postgres-relora` | `outgoing-postgres-relora` | PostgreSQL repository, private records, migrations. Tested alternative. |
| `bins/website` | `website` | Composition root: config → adapters → HTTP serve function. Never migrates. |
| `bins/cli` | `cli` | Composition root: config → adapters → CLI run function. Only migration runner. |
| `web/` | — | SvelteKit static SPA, feature-grouped, embedded into `website`. |
| `docker/web`, `docker/cli` | — | Per-target images/compose; root build context. |
| `scripts/` | — | `check-architecture.py`, `check-docs.py` (stdlib only). |

Domain folders: `entities/ values/ events/ errors/ services/ ports/
repositories/`, one thing per file. Application: `use_cases/ dtos/`
plus actor and operational ports. Adapters group internals
(`middlewares/ routes/ types/`, `commands/ types/`,
`repositories/ records/ migrations/`).

## Dependency graph

```text
bins/website ──► incoming-http-axum ──┐
bins/cli ──────► incoming-cli-clap ───┤
     │                                ▼
     ├────► outgoing-*-relora ──► application ──► domain
     │              │                  ▲            ▲
     ├────► config  └──────────────────┴────────────┘
     └────► application        outgoing-conformance ──► domain
                               outgoing-* ──(dev)──► outgoing-conformance
```

Rules (enforced by `just check-architecture`):

- `domain` → `thiserror` only. No serde, env, clock, RNG, ID
  generation, logging subscriber.
- `application` → `domain`, `thiserror`. No env/clock/ID generation.
- `config` → `dotenvy`, `thiserror`; depended on only by `bins/`.
- Incoming adapters → `application`, `domain`; never `config`,
  outgoing adapters or each other.
- Outgoing adapters → `application`, `domain`; never incoming
  adapters, `config` or each other. Dev-dependency on `outgoing-conformance`
  is the one extra edge.
- `outgoing-conformance` → `domain`; never a concrete adapter.
- `bins/` → `domain` (port traits only, for wiring), `application`,
  `config`, adapters, `anyhow`, `tokio`,
  `tracing(-subscriber)`. No axum/clap types, no business logic.
- `async-trait` is banned everywhere; ports return `BoxFuture`.
- Production code never panics (tests exempt).

## Key decisions

ADRs [0001](../decisions/0001-hexagonal-architecture.md) (hexagonal),
[0010](../decisions/0010-ports-in-domain-boxfuture.md) (ports in
domain), [0011](../decisions/0011-port-error-ownership.md) (error
ownership), [0012](../decisions/0012-operational-ports-in-application.md)
(operational ports, config, bins),
[0013](../decisions/0013-adapter-web-docker-structure.md) (structure).
