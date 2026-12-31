# AGENTS.md

Canonical instructions for anyone — human or agent — changing this
codebase. Vendor shims (`GEMINI.md`, `.github/muse-instructions.md`,
`.cursor/rules/agents.mdc`) only point here; never duplicate rules in
them. Detail lives in `docs/`; this file is the short, checkable rulebook.

## Read first (in order; stop when you have enough)

1. This file.
2. `docs/README.md` — index; read only docs whose "read when" matches.
3. `docs/state/current.md` — handoff: done, in progress, next, gaps.
4. Nearest nested `AGENTS.md` (`crates/`, `web/`) for paths you edit.
5. Do not read all of `docs/` or the whole tree upfront.

## Non-negotiables

- Hexagonal architecture; dependencies point inwards. Enforced by
  `just check-architecture` (dependency allowlist + banned-pattern greps)
  and CI — fix the code, never weaken the check to pass.
- Business ports and repositories live in `domain`; adapters implement
  them. Operational ports (migration, readiness) live in `application` —
  the one documented exception (ADR 0012).
- No `async-trait` anywhere. Ports return the std-only `BoxFuture`
  alias exported from the domain crate root (ADR 0010).
- Only binaries read the environment, via `crates/config`. Adapters get
  typed settings values; domain/application never touch env, clock, RNG
  or ID generation — pass values in or define a port.
- Boundary DTOs live in the incoming adapter owning the boundary.
  TypeScript types are generated from HTTP DTOs (`just gen-types`) into
  `web/src/lib/api/generated/` and committed; never hand-edit them,
  never expose domain types as API shapes.
- All dependency versions are defined once in root `Cargo.toml`;
  member crates inherit with `workspace = true`.
- Errors: `thiserror` typed errors in domain/application/adapters,
  `anyhow` only in binaries. Port error types sit beside their traits
  in domain (ADR 0011); driver errors never leak inwards. HTTP errors
  are RFC 9457 `application/problem+json` with stable `code` and
  correlation ID; CLI exits 0/1/2. Internal errors: generic 500,
  logged once at the boundary.
- Migrations are explicit and forward-only (`just migrate`). The
  website never migrates on startup; it reports not-ready while
  migrations are pending. Seeding is development-only.
- Auth is a seam, not a system (`docs/guides/authentication.md`):
  use cases receive an explicit actor; one HTTP auth extractor point
  returns 401 problem+json. No sessions/JWTs bolted on the side.
- Never commit secrets. Never log secrets, tokens or personal data.

## The eight code-quality rules

1. **KISS** — simplest design that solves the actual problem; no port,
   adapter or crate unless it earns its place. A layer that only
   forwards calls gets deleted.
2. **YAGNI** — no speculative features, ports, adapters, config knobs
   or abstractions "for later".
3. **500-line limit** per source file (tests/generated excluded).
   Split into modules; never compress code to stay under it.
4. **Documentation** — every public API documented; decisions recorded
   in `docs/decisions/`; comments explain why, not what. Crate-level
   `//!` docs per crate; no per-crate READMEs.
5. **Tests** — everything that can meaningfully break, one behaviour
   per test, isolated and deterministic, happy path + boundaries +
   errors, serialisation round-trips, observable behaviour not
   implementation, no coverage-chasing duplication, property-based
   tests where invariants matter.
6. **Observability** — structured logs, traces and metrics where
   genuinely useful; health/readiness endpoints; correlation ID in
   logs and error responses; spans at boundaries, not every function.
7. **Production code never panics** — no `panic!`, `unwrap`, `expect`,
   `todo!`, `unimplemented!` or panicking indexing. Typed errors
   handled at the boundary. Tests are exempt.
8. **Strict Clippy** — `all` + `pedantic` + selected restriction
   lints; warnings are errors in CI. Exceptions are local
   `#[allow(...)]` with a written reason, never blanket disables.

## Commands (exact; from repository root)

```sh
just check            # Rust gate + architecture + docs checks
just check-web        # web gate: lint, format, svelte-check, vitest, build
just check-all        # both
just check-architecture  # dependency allowlist + banned patterns
just check-docs       # frontmatter, links, index, shims, line budgets
cargo nextest run -p domain <test_name>     # single Rust test
cd web && pnpm vitest run <path>            # single web test
just dev-api          # Axum API on 127.0.0.1:3000
just dev-web          # SvelteKit dev server, /api proxied
just migrate          # apply pending migrations (explicit)
just migrate-status   # applied vs pending
just gen-types        # regenerate TS types after DTO changes
just e2e              # Playwright against the real website binary
just docker-build     # web image (docker/web/Dockerfile)
just docker-build-cli # cli image (docker/cli/Dockerfile)
just audit            # cargo audit
just deny             # cargo deny check
```

Local tooling: `cargo install cargo-nextest cargo-audit cargo-deny`.

## Placement rules (do this, not that)

- Domain: `entities/ values/ events/ errors/ services/ ports/
  repositories/`, one thing per file, plural folders, snake_case
  operation names shared across route/use case/repository.
- Repository vs port: stores/retrieves domain objects (database, file
  storage, search index, cache) = `repositories/`; acts on the outside
  world (email, payments, publishing) = `ports/`.
- Application: `use_cases/` (one per file; the use-case struct is the
  driving port — no trait per use case, no `services/` layer until
  shared orchestration genuinely appears, via ADR), `dtos/`, actor
  type, operational ports. Atomic port methods first; Unit of Work
  only for cross-repository atomicity (`docs/guides/unit-of-work.md`).
- Adapters: `crates/infrastructure/{incoming,outgoing}/<capability>-
  <implementation>`, direction in the package name
  (`incoming-http-axum`). Grouped internals, one per file:
  HTTP `middlewares/ routes/<resource>/ types/`; CLI `commands/
  types/`; outgoing `repositories/ records/ migrations/`. Types used
  by one route may live with that route (anti-fragmentation).
- Adapters never depend on each other or on `config`. Bins are wiring
  only: config + tracing + runtime, calling adapter serve/run
  functions — no axum/clap types in `bins/`.
- Web: feature-grouped `web/src/lib/features/<feature>/`
  (components/api/types), shared `components/ui/` (shadcn-svelte,
  CLI-installed only), thin routes. See `web/AGENTS.md`.
- Docker: `docker/<target>/{Dockerfile,compose.yml}` per deployable,
  root build context, `.dockerignore` at root. Dev services only in
  `docker/web/dev.compose.yml`.

## Docs protocol

- Kinds: `docs/decisions/` (ADRs), `specs/NNNN-feature/`
  (spec/plan/tasks), `guides/`, `reference/`, `runbooks/`,
  `research/`, `state/current.md`, `templates/`. No `docs/memory/`.
- Same change: code + tests + docs. New doc = index line in
  `docs/README.md` + frontmatter (title, kind, status, created,
  updated). Decision = ADR before/with code; supersede, never
  silently edit an accepted ADR (typo/link fixes excepted).
- Rewrite `docs/state/current.md` at handoff (≤100 lines); history
  lives in git. Durable learnings go in the repo, not chat memory.
- The notes example is a removable vertical slice: replace it, do
  not build real features on top of it.

## Ask first / never

- Ask before: adding a dependency, a new crate/adapter/port, schema
  changes, public API breaks, licence changes, destructive or
  production actions, weakening any rule or check in this file.
- Conflicting or stale docs: stop and report the conflict; do not
  silently pick one. If a rule genuinely does not fit, change it
  here in the open, with the reason — never quietly weaken it.
- Report commands actually run and their results; never claim a gate
  passed that you did not run.
