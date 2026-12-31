---
title: Tasks 0001: Template restructure
kind: tasks
status: implemented
created: 2026-12-31
updated: 2026-12-31
---

# Tasks 0001: Template restructure

## Rust

- [x] Domain: entities/values/events/errors/services/ports/repositories
- [x] `BoxFuture` alias; remove `async-trait` everywhere
- [x] Port-contract errors beside traits; invariant errors separate
- [x] Application: use_cases/dtos/actor/operational ports; no services layer
- [x] Grouped adapter internals (middlewares/routes/types, commands, records)
- [x] Config only in bins; bins wiring-only (no axum/clap)
- [x] Shared repository conformance suite for both Relora adapters

## Web

- [x] Feature-grouped notes slice; thin routes
- [x] Real shadcn-svelte CLI install; `components.json` verified

## Docker, docs, CI

- [x] `docker/web/{Dockerfile,compose.yml,dev.compose.yml}`, `docker/cli/{Dockerfile,compose.yml}`
- [x] Root `AGENTS.md` ≤180 lines, nested deltas, vendor shims
- [x] `docs/` standard; ADRs 0001–0009 migrated, 0010–0014 added
- [x] `scripts/check-architecture.py`, `scripts/check-docs.py`
- [x] justfile recipes; CI docs/architecture job; two-image release
- [x] README and CHANGELOG updated (breaking change + migration notes)

## Verification

- [ ] Full gate green in CI (`just check`, `just check-web`, e2e, database)
- [ ] Both images built and published by a `v*` tag release
- [ ] Fresh-agent switching test recorded in `docs/state/current.md`
