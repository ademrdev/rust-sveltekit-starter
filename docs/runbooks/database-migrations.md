---
title: Runbook: database migrations
kind: runbook
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Runbook: database migrations

Migrations are explicit and forward-only (ADR
[0007](../decisions/0007-explicit-forward-only-migrations.md)). The
website never migrates on startup; it reports not-ready on
`GET /ready` while migrations are pending.

## Writing a migration

1. Add a versioned migration file to the adapter that owns the schema
   (`crates/infrastructure/outgoing/<db>-relora/migrations/`), in both
   adapters while both examples ship. Never edit an applied
   migration — checksums detect it; write a new one.
2. Keep schema changes backward-compatible with currently running
   code. Zero-downtime changes use expand-and-contract: add new
   shape, deploy code writing both, backfill, contract later.
3. Down files, where Relora pairs them, are for local dev reset only,
   never the production rollback path.

## Applying

```sh
just migrate          # apply pending migrations
just migrate-status   # applied vs pending
just seed             # development seed data (never production)
```

In a deployed environment, run the same step inside the image:
`/usr/local/bin/cli migrate` (web image) or the cli image as a job.
Order: deploy image, run migrate, shift traffic (or accept brief
not-ready). A failed migration stops the deploy, not the running
service.

## Verifying

CI migrates a fresh database on SQLite and PostgreSQL, re-runs to
prove idempotence, then runs adapter tests. Locally, the same check
is `just migrate && just migrate && just migrate-status` against a
throwaway database (`APP_SQLITE_PATH` for SQLite, or
`docker/web/dev.compose.yml` for PostgreSQL).
