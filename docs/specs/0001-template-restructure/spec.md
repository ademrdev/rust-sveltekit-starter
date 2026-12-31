---
title: Spec 0001: Template restructure (hexagonal audit)
kind: spec
status: implemented
created: 2026-12-31
updated: 2026-12-31
---

# Spec 0001: Template restructure (hexagonal audit)

## Problem

An audit of the first template version found structure that did not
match its own rules: ports in application blurring repositories with
outside-world actions, `async-trait` hiding port signatures, flat
adapter internals, a shallow web structure with hand-written
shadcn-svelte imitations, a single root Dockerfile/compose, and no
standard place for decisions/research/state that an AI agent (or a
new human) can load token-efficiently and portably between agents.

## Goals

- Domain owns business contracts: entities/values/events/errors/
  services/ports/repositories, one per file; repository-vs-port rule
  is explicit and checkable.
- No `async-trait`; port signatures show their lifetimes (`BoxFuture`).
- Grouped adapter internals; feature-grouped web with real
  CLI-installed shadcn-svelte components.
- Per-target `docker/` (web + cli), dev-services compose separate
  from full-stack compose.
- Standardised `docs/` + short canonical `AGENTS.md` so the repo is
  the project memory and agents are interchangeable.
- Rules enforced in CI (architecture + docs checks), not prose alone.

## Non-goals

- No new product features; the notes slice stays a removable example.
- No auth system, no Unit-of-Work machinery baked in (documented
  reference only), no application-services layer, no Redis service.
- No behaviour change to the notes API/CLI beyond structure.

## Acceptance criteria

- `just check` (fmt, clippy, nextest, doc, architecture, docs),
  `just check-web` and `just e2e` pass; database CI job migrates
  fresh + idempotently on SQLite and PostgreSQL.
- `scripts/check-architecture.py` passes: dependency allowlist holds,
  no async-trait/env/clock/serde violations, no panicking prod code.
- `scripts/check-docs.py` passes: frontmatter, links, index, shims,
  line budgets.
- Both Docker images build from root context; release publishes both.
- A fresh agent with only the repo can state the architecture, run
  the gate and place a new feature correctly (switching test).

## Decisions

Recorded as ADRs [0010](../../decisions/0010-ports-in-domain-boxfuture.md)–[0014](../../decisions/0014-ai-agent-docs-standard.md);
research summaries in `docs/research/`.
