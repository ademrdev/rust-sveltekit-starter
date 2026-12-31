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

## In progress

- CI verification of the restructure (full gate: rust, web, database,
  e2e, docs/architecture) — pending at time of writing.
- Fresh-agent switching test (explain architecture, run gate, place a
  small change from the repo alone) — not yet recorded.

## Next

1. Confirm CI green; fix any drift the checks surface.
2. Record the switching-test result here; trim `AGENTS.md` if a fresh
   agent stumbles on discoverable content.
3. Tag a release to publish both images; verify GHCR tags.
4. Replace the notes slice with the first real feature when a project
   starts (README removal checklist).

## Known gaps / traps

- Docker builds are verified in CI/release, not on every dev machine;
  compose files are YAML-validated locally.
- shadcn-svelte CLI support for SvelteKit 3 is partial/undocumented;
  follow `docs/guides/shadcn-svelte.md` caveats before `add`.
- Generated projects do not receive template updates; breaking
  restructure notes are in `CHANGELOG.md`.
