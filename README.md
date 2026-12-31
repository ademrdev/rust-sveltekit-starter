# {{project-name}}

> {{description}}

A Rust + SvelteKit monorepo starter: hexagonal Rust workspace (Axum API,
CLI, SQLite **and** PostgreSQL examples via the Relora ORM) with a static
SvelteKit frontend embedded into a single deployable binary.

This project was generated from
[rust-sveltekit-starter](https://github.com/ademrdev/rust-sveltekit-starter).
Generated projects do **not** receive template updates — what you generate
is yours, including the job of keeping it current.

## Generate a project from the template

```sh
cargo +1.101.0 install cargo-generate   # pinned toolchain; see Quickstart
cargo generate --git https://github.com/ademrdev/rust-sveltekit-starter
```

You will be asked for a project name, description and author — nothing else.
There is no deletion wizard: examples ship in pairs (two databases, two
binaries) and you remove what the project does not need using the
[removal checklists](#removal-checklists) below. The repository is also
marked as a GitHub template if you prefer the "Use this template" button
(note: that route keeps the template's MIT `LICENSE` — delete or replace
it; see [Licence](#licence)).

## Quickstart

Prerequisites: Rust 1.101 (pinned by `rust-toolchain.toml` — rustup
installs it automatically on first `cargo` command inside the project),
Node 26, pnpm 12.31.0 (pinned via `packageManager`; `corepack enable`
picks it up), [`just`](https://github.com/casey/just) 1.51, and
cargo-nextest for the test runner. Install the Rust tools **with the
pinned toolchain**, not whatever your default toolchain happens to be —
recent cargo-nextest does not compile on older Rust:

```sh
rustup toolchain install 1.101.0
cargo +1.101.0 install cargo-generate cargo-nextest cargo-audit cargo-deny
```

```sh
just migrate    # create/migrate the SQLite database (data/app.db)
just dev-api    # Axum API on http://127.0.0.1:3000
just dev-web    # in a second terminal: SvelteKit dev server, /api proxied
```

Production build — static web build embedded in one binary:

```sh
just build                          # web build + cargo release build
APP_BIND_ADDR=127.0.0.1:3000 ./target/release/website
```

Or the container image (website entrypoint, `cli` alongside for migrations):

```sh
just docker-build
docker run --rm -p 3000:3000 -v app-data:/app/data {{project-name}}
```

A `cli`-only job image is available too (`just docker-build-cli`,
`docker/cli/Dockerfile`), and compose files live beside each Dockerfile
under `docker/` (see [Deployment](#deployment)).

Before pushing, run the same gates CI runs:

```sh
just check-all   # Rust: fmt, clippy, nextest, doc, architecture and
                 # docs checks. Web: lint, format, svelte-check,
                 # vitest, build.
cd web && pnpm exec playwright install chromium   # one-time browser download
just e2e         # Playwright against the real website binary
```

## Architecture

Hexagonal architecture: dependencies point inwards, components are easily
mocked, isolated and replaced, and the application core is
transport-independent (the same notes operations run over HTTP and the CLI).

```
crates/
  domain/                          Entities, values, events, errors,
                                   services, ports, repositories. No I/O.
  application/                     Use cases, DTOs, actor, operational
                                   ports. Depends on domain.
  config/                          Env vars -> typed structs. Binaries only.
  infrastructure/
    incoming/http-axum/            Axum API, DTOs, embedded web assets.
    incoming/cli-clap/             CLI commands over the same core.
    outgoing/sqlite-relora/        SQLite adapter (default wiring).
    outgoing/postgres-relora/      PostgreSQL adapter (tested alternative).
    outgoing/conformance/          Shared repository conformance suite.
bins/
  website/                         Composition root: HTTP server binary.
  cli/                             Composition root: migrate/seed/notes CLI.
web/                               SvelteKit frontend (static build).
docker/web/, docker/cli/           Per-target images and compose files.
docs/                              Decisions, specs, guides, reference,
                                   research, runbooks, state (index:
                                   docs/README.md).
scripts/                           Architecture + docs checks (CI gates).
```

| Crate | Package | Role |
| --- | --- | --- |
| `crates/domain` | `domain` | Entities, values, events, invariant errors, domain services, business ports and repositories (traits returning `BoxFuture`, error types beside traits). Only dependency: `thiserror`. |
| `crates/application` | `application` | Use cases (the driving ports), DTOs, actor identity, operational ports (migration/readiness). Depends on domain only. |
| `crates/config` | `config` | Hand-rolled env-var loader into typed structs; validates everything at startup. Used only by binaries. |
| `crates/infrastructure/incoming/http-axum` | `incoming-http-axum` | Axum routes, boundary DTOs (ts-rs source), RFC 9457 problem+json errors, rust-embed static serving behind the `embed-web` feature. |
| `crates/infrastructure/incoming/cli-clap` | `incoming-cli-clap` | Clap CLI: notes CRUD, `migrate`, `migrate status`, `seed`. Exit codes 0/1/2. |
| `crates/infrastructure/outgoing/sqlite-relora` | `outgoing-sqlite-relora` | Relora models, migrations and repository for SQLite. |
| `crates/infrastructure/outgoing/postgres-relora` | `outgoing-postgres-relora` | Relora models, migrations and repository for PostgreSQL. |
| `crates/infrastructure/outgoing/conformance` | `outgoing-conformance` | Test-support: shared repository conformance suite both database adapters run. |
| `bins/website` | `website` | Wires config + adapters into the HTTP server. Never migrates; reports not-ready while migrations are pending. |
| `bins/cli` | `cli` | Wires config + adapters into the CLI. The only place migrations run. |
| `web/` | — | SvelteKit (adapter-static SPA, SSR off), shadcn-svelte on Tailwind v4, typed fetch wrapper over ts-rs generated types. |

Adapters are named **capability-implementation** (`http-axum`,
`sqlite-relora`), direction kept in the package name, so replacements can
sit side by side during a migration. All dependency versions are defined
once in the root `Cargo.toml`; member crates inherit via `workspace = true`.
Each crate documents itself with crate-level `//!` docs (purpose,
boundaries, removal notes) — there are no per-crate READMEs.

The **notes** example is one small vertical slice carried through every
layer — domain, port, both database adapters, HTTP API, CLI and the
SvelteKit page — with tests at each level. It exists to be read, then
deleted and replaced by your first real feature.

### Code-quality rules

Eight rules govern this codebase; [AGENTS.md](AGENTS.md) states them in
full with their sharp edges:

1. **KISS** — always; it disciplines the architecture itself.
2. **YAGNI** — no speculative features, ports, adapters or configuration.
3. **500-line limit** per source file (tests and generated code excluded).
4. **Documentation** — every public API documented; decisions recorded as
   ADRs; comments explain why, not what.
5. **Tests** — everything that can meaningfully break, one behaviour per
   test, no coverage-chasing duplication.
6. **Observability** — structured logs, traces, correlation IDs, health and
   readiness endpoints; never log secrets or personal data.
7. **Production code never panics** — typed errors handled at the boundary.
8. **Strict Clippy** — `all` + `pedantic`, warnings are errors in CI.

Why things are the way they are is recorded in [docs/decisions/](docs/decisions/);
start from the [docs index](docs/README.md) and
[docs/state/current.md](docs/state/current.md). Agents: `AGENTS.md` is
the canonical rulebook (nested deltas in `crates/` and `web/`).

## Configuration

Environment variables only in production — no config files. `.env.example`
documents every variable; copy it to `.env` for local development
convenience (`.env` is gitignored and dockerignored). Startup validation
reports all problems at once and exits cleanly; secrets and production
values have no defaults and fail fast. `GET /api/config` exposes a separate
allowlisted public struct for the frontend — never the real config.

| Variable | Default | Meaning |
| --- | --- | --- |
| `APP_NAME` | project name | Display name, exposed via `/api/config`. |
| `APP_ENV` | `development` | Environment name (e.g. `production`). |
| `APP_BIND_ADDR` | `127.0.0.1:3000` | Address the website binary binds. The Docker image sets `0.0.0.0:3000`. |
| `PORT` | — | If set, overrides the port in `APP_BIND_ADDR` (platform convention). |
| `APP_LOG_LEVEL` | `info` | Log filter level. |
| `APP_DATABASE_KIND` | `sqlite` | `sqlite` or `postgres`. Selects which adapter the binaries wire up. |
| `APP_SQLITE_PATH` | `data/app.db` | SQLite database file (when kind is `sqlite`). |
| `DATABASE_URL` | — | PostgreSQL connection string (required when kind is `postgres`). The one variable without the `APP_` prefix, by ecosystem convention. |

## Databases and migrations

SQLite and PostgreSQL are **selectable examples, not a runtime feature**:
each lives in its own outgoing adapter crate implementing the same
domain repository, with its own Relora models, migrations and dependencies.
SQLite is the default wiring so the template runs with no external service;
PostgreSQL is the tested alternative. Pick one per project and remove the
other ([checklist](#remove-the-postgresql-adapter)).

Migrations are explicit and forward-only:

```sh
just migrate          # apply pending migrations
just migrate-status   # applied vs pending
just seed             # development seed data (never in production)
```

The website binary never migrates on startup — it checks schema
compatibility and reports not-ready (`GET /ready`) while migrations are
pending. It observes; it does not mutate. Rollback is a restore or a new
forward migration; see [ADR 0007](docs/decisions/0007-explicit-forward-only-migrations.md)
for expand-and-contract.

For local PostgreSQL development, `just dev-services` starts one via
`docker/web/dev.compose.yml` (development services only — not a
production mechanism), then:

```sh
APP_DATABASE_KIND=postgres \
DATABASE_URL=postgres://app:app@localhost:5432/app \
just migrate
```

**SQLite honesty:** SQLite means a persistent volume, exactly **one**
instance (no horizontal scaling), and a backup story you actually run —
Litestream-style continuous replication is the sanctioned pattern, not
baked in. If the project outgrows that, that is what the PostgreSQL
adapter is for. See [docs/guides/deployment.md](docs/guides/deployment.md).

## API types

TypeScript types are generated from the Rust boundary DTOs with
[ts-rs](https://github.com/Aleph-Alpha/ts-rs) into
`web/src/lib/api/generated/` and committed. After changing a DTO:

```sh
just gen-types
```

CI regenerates and fails on drift. The frontend calls the API through a
hand-written typed fetch wrapper; all paths are relative (`/api/...`), so
there is no CORS anywhere. **Upgrade trigger:** when the API becomes public
or grows beyond roughly 15 endpoints, move to OpenAPI (utoipa +
openapi-typescript/openapi-fetch) — [ADR 0008](docs/decisions/0008-ts-rs-over-openapi.md)
records why ts-rs is right until then.

## Authentication

The template ships auth-ready **seams**, not an auth system: application
commands receive an explicit actor identity, and the HTTP adapter has one
documented authentication extractor point returning 401 problem+json.
[docs/guides/authentication.md](docs/guides/authentication.md) records the sanctioned
pattern for projects that need auth — server-side sessions with HttpOnly,
Secure, SameSite cookies, Argon2id password hashing, and why JWTs in
localStorage are banned here.

## Deployment

Per-target Dockerfiles under `docker/`: `docker/web/Dockerfile` (pnpm
web build, Rust binaries with the frontend embedded, minimal non-root
runtime, `website` entrypoint with `cli` alongside for migrations) and
`docker/cli/Dockerfile` (`cli`-only job image). Build context is the
repository root for both. Compose files sit beside them:
`docker/web/compose.yml` (app + PostgreSQL),
`docker/web/dev.compose.yml` (dev services only) and
`docker/cli/compose.yml` (CLI job behind a profile). No platform files
are baked in; [docs/guides/deployment.md](docs/guides/deployment.md)
has copy-and-adjust recipes for Fly.io, InstaBox and a plain VPS.

There is no automatic deployment. Pushing a `v*` tag builds and
publishes both images to GHCR (`<repo>` and `<repo>-cli`); deploying is
a deliberate act. CD is per-project.

## CI

GitHub Actions, Linux only, parallel jobs, read-only permissions,
concurrency cancellation:

- **Rust** — fmt, Clippy warnings-as-errors, nextest, cargo-machete,
  `cargo doc` warnings-as-errors, `cargo audit`, `cargo deny`, typos,
  ts-rs drift check.
- **Web** — pnpm frozen-lockfile install, ESLint, Prettier, svelte-check,
  Vitest, production build.
- **Database** — fresh migrate + idempotent re-migrate + adapter tests on
  both SQLite and a PostgreSQL service container.
- **End-to-end** — Playwright Chromium against the real `embed-web` binary
  with a throwaway database.
- **Docs and architecture** — frontmatter/links/index/shim checks and
  the dependency allowlist + banned-pattern greps
  (`scripts/check-docs.py`, `scripts/check-architecture.py`).

Deliberately not gates: coverage (reported only — a coverage gate rewards
duplicated tests), mutation testing (weekly workflow, domain + application
only), grouped weekly Dependabot for Cargo, pnpm, GitHub Actions and both
Dockerfiles.

**Branch protection** cannot be baked into a template repository, so set it
up in your generated project: require the five CI jobs to pass before
merging to `main`, and require branches to be up to date.

## Removal checklists

### Remove the PostgreSQL adapter

1. Delete `crates/infrastructure/outgoing/postgres-relora/`.
2. Remove it from the workspace members and root `Cargo.toml` dependencies,
   and from the composition roots in `bins/website` and `bins/cli`
   (the `postgres` arm of adapter selection).
3. Remove `DATABASE_URL` handling from `crates/config` and `.env.example`
   if nothing else uses it; `APP_DATABASE_KIND` can go too once only one
   database remains.
4. Remove the PostgreSQL service and steps from the `database` CI job;
   simplify `docker/web/compose.yml` and delete
   `docker/web/dev.compose.yml` if nothing else needs dev services.
5. `cargo machete` and `just check-all` to confirm nothing dangles.

### Remove the SQLite adapter (keep PostgreSQL)

1. Delete `crates/infrastructure/outgoing/sqlite-relora/`, its workspace
   entry, root dependencies and the `sqlite` wiring in both binaries.
2. Make PostgreSQL the default: `APP_DATABASE_KIND` defaults to `postgres`
   (or remove the variable), `DATABASE_URL` becomes required, remove
   `APP_SQLITE_PATH` from config and `.env.example`.
3. Remove the SQLite steps from the `database` CI job; point `just
   e2e-serve` at a PostgreSQL database instead of the throwaway file.
4. Remove the `/app/data` volume notes from `docker/web/Dockerfile`
   and the deployment docs.

### Remove the CLI binary

Careful: the CLI is the only migration runner. Either keep it, or first
move `migrate` somewhere else (for example a `website migrate` subcommand)
— do not reintroduce auto-migrate on startup.

1. Delete `bins/cli/` and, if nothing else uses it,
   `crates/infrastructure/incoming/cli-clap/`.
2. Remove workspace entries, root dependencies, the `cli` copy from
   `docker/web/Dockerfile`, the whole `docker/cli/` directory, and the
   `migrate`/`seed`/`build-cli`/`docker-build-cli` justfile recipes
   (pointing them at the replacement runner).

### Remove the notes example

The slice is deletable as a unit:

1. Domain: note entity/values/errors in `crates/domain/src/`
   (`entities/`, `values/`, `errors/`) and the note repository trait
   in `repositories/`.
2. Application: note use cases in `crates/application/src/use_cases/`
   and note DTOs in `dtos/`.
3. Adapters: note routes/DTOs in `incoming-http-axum`, note commands in
   `incoming-cli-clap`, note records/repositories/migrations in both
   outgoing adapters, the note conformance suite cases, and seed data.
4. Web: the notes route and `web/src/lib/features/notes/`, then
   `just gen-types` to drop the generated note types.
5. Tests at each level, including the Playwright CRUD test — replace it
   with an equivalent test for your first real feature.
6. `just check-all` and `just e2e` green before committing the deletion.

### Remove the template licence

Generated projects default to **proprietary** (no licence). cargo-generate
does not copy the template's `LICENSE`; GitHub-template copies do include
it — delete it if you do not want your project under MIT. See below.

## Licence

The template itself is MIT-licensed (see `LICENSE` in the template
repository). A generated project starts with **no licence** — proprietary
by default, all rights reserved. To open-source it instead, add a
`LICENSE` file with your chosen licence text (MIT or Apache-2.0 are the
usual picks) and state the licence here; for dual licensing add both
`LICENSE-MIT` and `LICENSE-APACHE` and say so. Do this deliberately, not
by inheriting the template's licence by accident.
