---
title: Current state
kind: state
status: current
created: 2026-12-31
updated: 2026-12-31
---

# Current state

Handoff note, rewritten at each handoff (≤100 lines). History lives in
git; decisions live in `docs/decisions/`; read `docs/README.md` first.

> **Generated from the template?** The state below describes the
> template repository at generation time, not your project. Rewrite
> this file as your project's first handoff (done / in progress /
> next / gaps) before relying on it.

## Done

- Template restructure implemented (spec
  `docs/specs/0001-template-restructure/`): domain-owned ports/
  repositories with `BoxFuture`, split error vocabularies,
  application use_cases/dtos/actor/operational ports, grouped adapter
  internals, config only in bins, bins wiring-only, shared repository
  conformance suite, `async-trait` removed.
- Web feature-grouped with real CLI-installed shadcn-svelte
  components and `components.json`.
- `docker/web/` + `docker/cli/` per-target images/compose; root
  Dockerfile/compose removed.
- Docs standard shipped: short `AGENTS.md`, nested deltas, vendor
  shims, `docs/` index/state/decisions/specs/guides/reference/
  runbooks/research/templates, ADRs 0001–0009 migrated, 0010–0014 new.
- Enforcement: `scripts/check-architecture.py` +
  `scripts/check-docs.py`, wired into `just check` and CI;
  release publishes web + cli images.
- Releases tagged `v0.1.0` and `v0.1.1` (2026-12-31): release
  workflow green for both, images published to GHCR as public
  packages `ghcr.io/ademrdev/rust-sveltekit-starter` and
  `ghcr.io/ademrdev/rust-sveltekit-starter-cli`, each tagged
  `v0.1.0`, `v0.1.1` and `latest` (verified via GitHub packages
  API). `v0.1.1` carries the stranger-test fixes.

## In progress

- Nothing in flight. CI verified green 2026-12-31 (rust, web,
  database, e2e, docs/architecture); fresh-agent switching test
  simulated from AGENTS.md + docs/ alone: architecture, rules, state
  and next step all statable without chat history.

- Dependabot PRs #1/#3/#4 merged 2026-12-31: Actions v7-era,
  Node 26 pins everywhere, web group with TypeScript held on 6.x
  (typescript-eslint lacks TS 7 support; Dependabot ignores TS
  majors). Main CI green after merges.
- Relora pinned at 0.1.2 (updated from 0.1.1, 2026-12-31; no API
  change). Unreleased also carries the Node 26 / Actions updates;
  no template release tagged for these yet.

## Next

1. Replace the notes slice with the first real feature when a project
   starts (README removal checklist).

## Known gaps / traps

- Docker verified 2026-12-31 on InstaBox (Docker 29.8.2): both
  images build from root context (web 172MB, cli 147MB); CLI
  migrate/status on a SQLite volume; web image serves /health,
  /ready, /api/* and the embedded shell; all three compose files
  pass `docker compose config`, dev services and the full
  app+PostgreSQL stack run (not-ready 503 before migrate, ready
  after). GHCR publishing verified with the `v0.1.0` and
  `v0.1.1` tags.
- shadcn-svelte CLI support for SvelteKit 3 is partial/undocumented;
  follow `docs/guides/shadcn-svelte.md` caveats before `add`.
- Generated projects do not receive template updates; breaking
  restructure notes are in `CHANGELOG.md`.
