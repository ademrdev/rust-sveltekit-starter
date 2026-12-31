---
title: 0007. Explicit, forward-only migrations
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0007. Explicit, forward-only migrations


## Context

Auto-migrating on application startup races when multiple instances start,
hides schema changes inside deploys, and makes a bad migration a boot loop.
Down migrations promise a rollback they rarely deliver safely once real
data exists. Both failure modes surface in production, at the worst time.

## Decision

Migrations are explicit, never automatic:

- Run via `bins/cli migrate` (wrapped as `just migrate`), with
  `migrate status` showing applied vs pending. The website binary never
  migrates on startup; it checks schema compatibility and reports not-ready
  (`GET /ready`) while migrations are pending. It observes, it does not
  mutate.
- Each database adapter owns versioned migration files, embedded in the
  binary, applied transactionally where supported, with checksums so an
  edited already-applied migration is detected.
- Forward-only: no down migrations are written or run as a rollback
  mechanism. Rollback is a restore from backup or a new forward migration.
  Zero-downtime changes use expand-and-contract (add new shape, deploy code
  writing both, backfill, contract in a later migration).
- Where Relora's migration tooling pairs an up file with a down file, the
  down file exists for local development convenience only (resetting a dev
  database); it is never the production rollback path.
- Seeding is a separate explicit development-only command, never automatic,
  never in production.
- CI migrates a fresh database on both SQLite and PostgreSQL, re-runs to
  prove idempotence, then runs adapter tests against the migrated schema.

## Consequences

- Deploys have an explicit, observable migration step (see
  ../guides/deployment.md for per-platform recipes); a failed migration stops
  the deploy, not the running service.
- Discipline required: schema changes must be backward-compatible with the
  currently running code until the contract step. That discipline is the
  price of safe deploys, and expand-and-contract documents how.
