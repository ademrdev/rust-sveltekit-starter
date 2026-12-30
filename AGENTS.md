# AGENTS.md

Instructions for anyone — human or agent — changing this codebase. These
rules are the point of the template; do not quietly weaken them. If a rule
genuinely does not fit, change it here in the open, with the reason.

## Architecture

Hexagonal architecture. Dependencies point inwards; the core knows nothing
about transports, databases or the environment.

```
crates/domain            Pure domain types and rules. No I/O, no framework
                         dependencies, no serialisation concerns leaking in.
crates/application       Use cases and ports (traits). Depends on domain
                         only. Commands carry an explicit actor identity.
crates/config            Environment-variable loading into typed structs.
                         Used ONLY by the binaries (composition roots).
crates/infrastructure/
  incoming/http-axum     Package incoming-http-axum. Axum routes, boundary
                         DTOs, problem+json errors, embedded web assets.
  incoming/cli-clap      Package incoming-cli-clap. CLI commands over the
                         same application core.
  outgoing/sqlite-relora     Package outgoing-sqlite-relora.
  outgoing/postgres-relora   Package outgoing-postgres-relora.
bins/website             Composition root: config -> adapters -> HTTP server.
bins/cli                 Composition root: config -> adapters -> CLI.
web/                     SvelteKit frontend, built statically and embedded
                         into the website binary (embed-web feature).
```

Boundaries that must hold:

- **Domain depends on nothing.** No database, HTTP, config or ORM types.
  ORM models live in the outgoing adapters; domain entities stay separate.
- **Application defines ports; adapters implement them.** Ports define their
  own error types. Outgoing adapters map Relora/database errors into port
  errors — driver error types never leak inwards.
- **Adapters are named capability-implementation** (`http-axum`, `cli-clap`,
  `sqlite-relora`, `postgres-relora`), with the direction kept in the package
  name (`incoming-http-axum`). New adapters follow the pattern without
  discussion: `outgoing/smtp-lettre`, `incoming/grpc-tonic`, `outgoing/s3-aws`.
  Core crates keep plain names (`domain`, `application`, `config`); no
  project prefix anywhere.
- **Only binaries read the environment**, via `crates/config`. Domain and
  application never touch env vars; adapters receive typed settings structs
  from the composition root, so tests construct structs directly.
- **Boundary DTOs live in the incoming adapter** that owns the boundary.
  TypeScript types are generated from the HTTP DTOs with ts-rs into
  `web/src/lib/api/generated/` (`just gen-types`) and committed; never
  hand-edit generated files, and never expose domain types directly as API
  shapes.
- **All dependency versions are defined once** in the root `Cargo.toml`
  workspace table; member crates inherit with `workspace = true`.
- **Errors:** `thiserror` typed errors in domain/application/adapters;
  `anyhow` only in the binaries. HTTP errors are RFC 9457
  `application/problem+json` with a stable machine-readable `code` and the
  correlation ID; internal errors return a generic 500 and are logged once
  at the boundary. CLI failures go to stderr with exit codes 0/1/2.
- **Migrations are explicit and forward-only** (`just migrate`). The website
  binary never migrates on startup; it reports not-ready while migrations
  are pending. Seeding is a separate development-only command.
- **Authentication is a seam, not a system** (see docs/authentication.md):
  application commands receive an explicit actor; the HTTP adapter has one
  documented auth extractor point returning 401 problem+json. Do not bolt
  sessions or JWTs onto the side — follow the sanctioned pattern.

## The eight code-quality rules

### 1. KISS — always

The simplest design that solves the actual problem wins. This disciplines
the hexagonal architecture itself: no port, adapter or extra crate unless it
earns its place through testing, isolation or replaceability. If a layer
only forwards calls, delete the layer.

### 2. YAGNI — no speculative anything

Only proven, repeated needs are baked in. No speculative features, ports,
adapters, configuration knobs or abstractions "for later". Later can add
them when the need is real and understood.

### 3. 500-line limit per source file

Hard threshold, excluding tests and generated code. At the threshold, split
into multiple modules — do not negotiate with the limit, and do not compress
code into unreadable lines to stay under it.

### 4. Documentation

Every public API is documented. Architectural decisions are recorded as ADRs
in `docs/adr/`. Comments explain **why**, not what the code plainly does.
Non-public functions and structs are documented when their purpose or
invariants are not obvious. Each crate carries crate-level `//!` docs
(purpose, boundaries, removal notes); there are no per-crate READMEs.

### 5. Tests

Test everything that can meaningfully break, including functions and
serialisation. Keep tests on target:

- One behaviour per test; isolated and deterministic (no wall clock, no
  network, no shared mutable state).
- Cover the happy path, boundaries and errors for every behaviour — without
  inventing artificial edge cases where none meaningfully exists.
- Serialisation gets round-trip and contract-compatibility tests; error
  mappings are pinned (application error -> status, code, serialised shape).
- Test observable behaviour, not implementation details.
- Never duplicate the same behaviour across layers to inflate coverage;
  there is deliberately no coverage gate.
- Property-based tests where invariants matter.

### 6. Observability

Structured logs, OpenTelemetry traces, and metrics where genuinely useful.
Health and readiness endpoints always. A correlation ID is propagated
through each request and appears in logs and error responses. Spans sit at
incoming/outgoing boundaries and around important operations — not on every
function. Errors are logged once, with diagnostic context, at the boundary
that handles them. **Never log secrets, tokens or personal data**; secret
config values use a redacted-`Debug` wrapper type.

### 7. Production code never panics

No `panic!`, `unwrap`, `expect`, `todo!`, `unimplemented!` or unchecked
indexing that can panic in production code. Errors are returned as typed
results and handled at the boundary. Invalid startup configuration exits
cleanly with a clear error listing every problem at once. Tests are exempt.

### 8. Strict Clippy

Clippy `all` + `pedantic` across the workspace, plus selected restriction
lints that support the other rules (for example banning `unwrap`/`expect`
in production code). Not nursery, not the full restriction group wholesale.
Warnings are errors in CI. An exception is a local `#[allow(...)]` with a
written reason — never a blanket disable, and warnings are never ignored.

## Commands

```sh
just              # list recipes
just migrate      # apply pending migrations (explicit, never automatic)
just dev-api      # Axum API on 127.0.0.1:3000
just dev-web      # SvelteKit dev server, /api proxied to the API
just check        # Rust gate: fmt, clippy, nextest, doc (mirrors CI)
just check-web    # web gate: lint, format, svelte-check, vitest, build
just check-all    # both
just gen-types    # regenerate TypeScript types after changing DTOs
just e2e          # Playwright against the real website binary
just audit        # cargo audit
just deny         # cargo deny check
```

Local tooling: `cargo install cargo-nextest cargo-audit cargo-deny`.

## Working agreements

- Match the surrounding code's style, naming and comment density.
- A change that alters a settled decision updates the relevant ADR (or adds
  a superseding one) in the same change.
- The notes example is a removable vertical slice, not a foundation: do not
  build real features on top of it; replace it.
- Generated projects do not receive template updates. Improvements made in a
  generated project that belong in the template go back to the template
  repository deliberately, by hand.
