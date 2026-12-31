# Task runner recipes. Thin by design: each recipe delegates to cargo or to
# a pnpm script in web/package.json, so CI and local runs cannot drift apart.
# Run `just` (or `just --list`) to see everything.
#
# One-time local tooling:
#   cargo install cargo-nextest   # test runner used by `just check`
#   cargo install cargo-audit cargo-deny   # for `just audit` / `just deny`

# List available recipes.
default:
    @just --list

# Run the API server (Axum) with the SQLite default wiring.
# The web frontend is served separately in development: `just dev-web`.
dev-api:
    cargo run -p website

# Run the SvelteKit dev server; /api is proxied to the API on port 3000.
dev-web:
    cd web && pnpm dev

# Production build: static web build embedded into the website binary.
build:
    cd web && pnpm install --frozen-lockfile && pnpm build
    cargo build --release -p website --features embed-web

# Build the CLI binary (migrations, seeding, notes operations).
build-cli:
    cargo build --release -p cli

# Architecture gate: dependency allowlist + banned-pattern greps.
check-architecture:
    python3 scripts/check-architecture.py

# Docs gate: frontmatter, links, index, shims, line budgets.
check-docs:
    python3 scripts/check-docs.py

# Rust gate plus architecture and docs (requires cargo-nextest).
check: check-architecture check-docs
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo nextest run --workspace
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Everything CI gates on the web side.
check-web:
    cd web && pnpm install --frozen-lockfile
    cd web && pnpm lint
    cd web && pnpm format:check
    cd web && pnpm check
    cd web && pnpm test
    cd web && pnpm build

# Full local gate, mirroring CI (minus the database and e2e jobs).
check-all: check check-web

# Run the Rust test suite.
test:
    cargo nextest run --workspace

# Apply pending database migrations. Explicit, never automatic: the website
# binary only reports not-ready when migrations are pending.
migrate:
    cargo run -p cli -- migrate

# Show applied vs pending migrations.
migrate-status:
    cargo run -p cli -- migrate status

# Seed development data. Development only; never run in production.
seed:
    cargo run -p cli -- seed

# Regenerate the TypeScript API types from the Rust boundary DTOs (ts-rs).
# The generated files are committed; CI fails if they drift from the DTOs.
gen-types:
    TS_RS_EXPORT_DIR="$PWD/web/src/lib/api/generated" cargo test -p incoming-http-axum export_bindings

# Serve the real production binary for Playwright: builds the web frontend,
# embeds it, migrates a throwaway SQLite database, then execs the website
# on 127.0.0.1:4174. Playwright's webServer runs this recipe.
e2e-serve:
    #!/usr/bin/env bash
    set -euo pipefail
    cd web && pnpm install --frozen-lockfile && pnpm build
    cd ..
    cargo build -p website --features embed-web -p cli
    tmp_dir="$(mktemp -d)"
    export APP_DATABASE_KIND=sqlite
    export APP_SQLITE_PATH="$tmp_dir/e2e.db"
    export APP_BIND_ADDR="127.0.0.1:4174"
    ./target/debug/cli migrate
    exec ./target/debug/website

# Run the Playwright end-to-end tests against the real website binary.
e2e:
    cd web && pnpm test:e2e

# Build the web Docker image (docker/web/Dockerfile, root context).
docker-build:
    docker build -f docker/web/Dockerfile -t rust-sveltekit-starter .

# Build the CLI Docker image (cli entrypoint only, for job runners).
docker-build-cli:
    docker build -f docker/cli/Dockerfile -t rust-sveltekit-starter-cli .

# Start dev services only (PostgreSQL via docker/web/dev.compose.yml).
dev-services:
    docker compose -f docker/web/dev.compose.yml up -d

# Stop development services.
dev-services-down:
    docker compose -f docker/web/dev.compose.yml down

# Check dependencies against the RustSec advisory database.
audit:
    cargo audit

# Check licences, bans and sources against deny.toml.
deny:
    cargo deny check
