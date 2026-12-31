---
title: Plan 0001: Template restructure
kind: plan
status: implemented
created: 2026-12-31
updated: 2026-12-31
---

# Plan 0001: Template restructure

## Approach

Three parallel workstreams against the agreed decisions (ADRs
0010–0014), integrated by the full gate:

1. **Rust**: domain folders + ports/repositories with `BoxFuture`,
   error vocabularies split, application `use_cases/` + `dtos/` +
   actor + operational ports, grouped adapter internals, config out
   of the HTTP adapter, bins wiring-only, conformance suite shared by
   both Relora adapters, `async-trait` removed everywhere.
2. **Web**: feature-grouped `lib/features/notes/`, thin routes, real
   shadcn-svelte CLI install with `#lib` flags and `svelte-kit sync`
   before `add`, `components.json` verified.
3. **Docker/docs/CI**: `docker/{web,cli}/`, short `AGENTS.md` +
   nested deltas + vendor shims, `docs/` standard with migrated
   ADRs, `scripts/check-architecture.py` + `scripts/check-docs.py`,
   justfile recipes, CI docs/architecture job, two-image release,
   README/CHANGELOG updated.

## Contracts preserved

Notes HTTP API shapes and problem+json codes, CLI commands and exit
codes, env var names, migration files and checksums, generated
TypeScript types (regenerated, drift-checked).

## Risks

- Concurrent workstreams drifting on names (conformance crate, web
  feature paths, generated-types location): mitigated by the
  architecture/docs checks and a final integration pass.
- shadcn-svelte CLI vs SvelteKit 3 partial support: mitigations and
  fallback in `docs/guides/shadcn-svelte.md`.
- Docker not available on every dev machine: compose files are
  YAML-validated; image builds verified in CI/release.

## Verification

`just check`, `just check-web`, `just e2e`, database migrate-fresh +
idempotence on both adapters, YAML parse of workflows/compose,
fresh-agent switching test. CI result is the arbiter; see
`docs/state/current.md` for verification status.
