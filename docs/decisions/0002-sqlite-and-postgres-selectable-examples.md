---
title: 0002. SQLite and PostgreSQL as selectable examples
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0002. SQLite and PostgreSQL as selectable examples


## Context

Different projects need different databases: SQLite for single-instance,
zero-operations deployments; PostgreSQL for multi-instance or heavier data.
A template that picks one forces the other kind of project to retrofit. A
template that supports both at runtime in one adapter forces every project
to carry both forever.

## Decision

Ship both as paired examples. Each database is its own outgoing adapter
crate (`outgoing-sqlite-relora`, `outgoing-postgres-relora`) implementing
the same domain repository, with its own Relora models, migrations and
dependencies. SQLite is the default wiring so the template runs with no
external service; PostgreSQL is the tested alternative. The developer
chooses one per project and removes the other using the README checklist.
This is a per-project choice, not a runtime feature: `APP_DATABASE_KIND`
exists only while both examples are present.

Relora is the ORM. ORM models live in the adapters; domain entities stay
separate so ORM types never leak into domain/application.

## Consequences

- Removal is clean: crate, workspace entry, root dependencies, migrations,
  env vars, CI service.
- CI must keep both adapters honest (fresh migrate, idempotence, adapter
  tests) or the unchosen example rots. It does, in the `database` job.
- The port must be expressible on both databases, which constrains it to
  portable operations. Accepted for a starter; a project that commits to
  one database can then use its full feature set.
- SQLite's limits are documented honestly: persistent volume, single
  instance, explicit backup story (see ../guides/deployment.md).
