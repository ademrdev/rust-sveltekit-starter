---
title: 0013. Grouped adapter internals, feature-grouped web, per-target docker/
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0013. Grouped adapter internals, feature-grouped web, per-target docker/

## Context

The first template version had flat adapter internals (a 549-line CLI
`lib.rs`), a shallow web structure with hand-written shadcn-svelte
imitations (no `components.json`, so the CLI workflow could not be
followed), and a single root `Dockerfile`/`docker-compose.yml` that
could not express "dev services only" or a separate CLI image.

## Decision

- **Adapters group internals, one per file**: HTTP
  `middlewares/ routes/<resource>/ types/`; CLI `commands/ types/`;
  outgoing `repositories/ records/ migrations/`. Guardrail: grouping
  must not become fragmentation — a file per operation is right, a
  file per trivial helper is not; types used by one route may live
  with that route.
- **Web is feature-grouped**: `web/src/lib/features/<feature>/`
  (components/api/types), shared `components/ui/` primitives separate
  from layout components, thin routes. shadcn-svelte components are
  real CLI-installed components (`components.json` present), with the
  SvelteKit 3 caveats in `docs/guides/shadcn-svelte.md`.
- **Docker is per-target**: `docker/web/{Dockerfile,compose.yml,
  dev.compose.yml}` and `docker/cli/{Dockerfile,compose.yml}`. Build
  context stays the repository root (`context: ../..`, explicit
  `dockerfile:`), `.dockerignore` at root. Shared build stages are
  duplicated between Dockerfiles so each reads alone (KISS over a
  shared base/bake file). The web image contains `website`
  (entrypoint, `embed-web`) plus `cli` for migrations in the deployed
  environment; the cli image is `cli` only. `dev.compose.yml` starts
  dev services only (PostgreSQL; Redis as a commented example, not a
  shipped service).
- Naming: `docker/` singular; plural folder names uniformly
  (`use_cases`, `dtos`, `middlewares`); snake_case operation files,
  same operation name across route/use case/repository.
- Tests: unit tests beside the file, integration tests in the crate
  `tests/`, a shared repository conformance suite both Relora
  adapters run, architecture checks in CI.

## Considered options

- Shared Docker base stage / bake file: rejected; duplication is
  smaller than the machinery at two targets. Revisit at three+.
- `dockers/` plural: rejected; `docker/` is the common convention.
- Hand-maintained shadcn components: rejected; fails as an example of
  the chosen workflow.

## Consequences

- Release publishes two images (web + cli) on a `v*` tag.
- Confirmation: CI docs/architecture job; compose files are
  YAML-validated; `just docker-build` / `just docker-build-cli`.
