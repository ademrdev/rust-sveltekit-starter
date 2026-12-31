# Changelog

All notable changes to the template are recorded here. Generated
projects do **not** receive template updates: this changelog is how a
generated project learns what changed upstream and decides what to
port by hand. Format loosely follows Keep a Changelog; versions are
the template's release tags.

## Unreleased

### Changed

- Relora updated 0.1.1 → 0.1.2 (housekeeping release, no API or
  behaviour change; lockfile diff is the six Relora crates only).

- Node moved from 24 to 26 everywhere (CI, Docker web stage, README
  prerequisite): Node 26 is Active LTS since 2026-10-28, 24 is in
  Maintenance. `@types/node` 26 and `tailwind-variants` 4 adopted.
- GitHub Actions updated (checkout v7, setup-node v7,
  pnpm/action-setup v6, upload-artifact v7), clearing the Node 20
  action deprecation warnings.
- TypeScript held on 6.x: typescript-eslint does not support TS 7 yet
  (typescript-eslint#10940); Dependabot ignores TS major updates
  until it does.

## v0.1.1 — 2026-12-31

### Fixed

- Stranger-test fixes: README now installs Rust tools with the pinned
  1.101 toolchain (cargo-nextest does not compile on older default
  toolchains) and documents the one-time Playwright browser download
  before `just e2e`; Docker image names and the default `APP_NAME`
  now use the generated project name instead of the template's; the
  generated `docs/state/current.md` now carries a banner telling
  generated projects to rewrite the template's state record.

## v0.1.0 — 2026-12-31

First tagged release of the template. Exercises GHCR publishing of
the web and cli images.

### Fixed

- SPA shell serving: the root path now always serves `200.html`
  (adapter-static SPA mode emits no `index.html`), and `Accept`
  parsing honours media ranges (`text/html`, `text/*`, `*/*`,
  q-values) instead of a substring check. Found by building and
  running the Docker images; Docker verification recorded in
  `docs/state/current.md`.

### Changed (breaking): hexagonal restructure

A structural breaking change following a hexagonal-architecture audit
(spec: `docs/specs/0001-template-restructure/`, ADRs 0010–0014). No
notes API/CLI behaviour change; everything below is placement,
contracts and tooling.

- **Ports/repositories moved from `application` to `domain`**, split
  into `domain/repositories/` (stores/retrieves domain objects) and
  `domain/ports/` (acts on the outside world). Domain layout is now
  `entities/ values/ events/ errors/ services/ ports/ repositories/`,
  one thing per file.
- **`async-trait` removed everywhere.** Port methods return the
  std-only `BoxFuture` alias exported from the domain crate root.
- **Error vocabularies split**: invariant errors in `domain/errors/`,
  port-contract errors beside their traits, `AppError` in application.
- **Application** is `use_cases/` + `dtos/` + actor + operational
  ports (migration/readiness — the documented exception). No
  application-services layer; use-case structs are the driving ports.
- **Adapters group internals** (`middlewares/ routes/ types/`,
  `commands/ types/`, `repositories/ records/ migrations/`); the HTTP
  adapter no longer depends on `config`; **bins are wiring only** (no
  axum/clap types). Shared repository conformance suite:
  `outgoing-conformance`.
- **Web is feature-grouped** (`lib/features/<feature>/`, thin routes)
  with real CLI-installed shadcn-svelte components and
  `components.json` (SvelteKit 3 caveats in
  `docs/guides/shadcn-svelte.md`).
- **Docker is per-target**: `docker/web/{Dockerfile,compose.yml,
  dev.compose.yml}` and `docker/cli/{Dockerfile,compose.yml}` replace
  the root `Dockerfile`/`docker-compose.yml`. Build context stays the
  repository root. Release now publishes two images (`<repo>` and
  `<repo>-cli`).
- **Docs standard**: short canonical `AGENTS.md` (≤180 lines) with
  nested `crates/`/`web/` deltas and thin vendor shims; `docs/` is
  index + state + decisions (ADRs moved from `docs/adr/` to
  `docs/decisions/`, 0010–0014 added) + specs + guides + reference +
  research + runbooks + templates. `docs/authentication.md` and
  `docs/deployment.md` moved under `docs/guides/`.
- **Enforcement**: `scripts/check-architecture.py` (dependency
  allowlist + banned patterns) and `scripts/check-docs.py`
  (frontmatter/links/index/shims/line budgets), wired into
  `just check` and a new CI job. New justfile recipes:
  `check-architecture`, `check-docs`, `docker-build-cli`,
  `dev-services`, `dev-services-down`.

### Migration notes for generated projects

Port by hand, in this order; each step keeps the gate green:

1. Move port/repository traits into domain folders, add `BoxFuture`,
   delete `async-trait` from manifests, split error types.
2. Reshape application into `use_cases/`/`dtos/`; move migration and
   readiness traits to operational ports; actor stays in application.
3. Group adapter internals; pass typed settings from bins instead of
   depending on `config`; strip axum/clap types from bins.
4. Feature-group the web slice; reinstall shadcn-svelte components
   via the CLI (sync first, verify `components.json` aliases).
5. Move Dockerfiles/compose into `docker/{web,cli}/`, update release
   workflow and Dependabot docker directories, delete root files.
6. Adopt the docs standard: shorten `AGENTS.md`, add nested deltas and
   shims, migrate ADRs to `docs/decisions/`, add the index/state and
   both check scripts, then run `just check` until clean.
