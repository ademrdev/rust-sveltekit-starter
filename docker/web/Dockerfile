# Web image: pnpm frontend build -> Rust binaries with the static frontend
# embedded -> minimal non-root runtime. The entrypoint is `website`; the
# `cli` binary is included alongside so migrations run in the deployed
# environment (`/usr/local/bin/cli migrate`). Migrations are explicit,
# never automatic: the website reports not-ready until they are applied.
#
# Build context is the repository root (Cargo workspace + web/):
#   docker build -f docker/web/Dockerfile -t rust-sveltekit-starter .
# Shared stages are duplicated in docker/cli/Dockerfile on purpose: each
# Dockerfile stays readable alone (see docs/decisions/0013).

# --- Stage 1: build the SvelteKit frontend (static output in web/build) ---
FROM node:24-alpine AS web
WORKDIR /app/web
RUN corepack enable && corepack prepare pnpm@12.31.0 --activate
COPY web/ ./
RUN pnpm install --frozen-lockfile && pnpm build

# --- Stage 2: build the Rust binaries with the frontend embedded ---
FROM rust:1.101-slim AS rust
WORKDIR /app
COPY . .
# Replace any local web/build with the fresh one from stage 1.
COPY --from=web /app/web/build ./web/build
RUN cargo build --release --locked -p website --features embed-web -p cli

# --- Stage 3: minimal runtime ---
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /app app \
    && mkdir -p /app/data \
    && chown -R app:app /app
COPY --from=rust /app/target/release/website /usr/local/bin/website
COPY --from=rust /app/target/release/cli /usr/local/bin/cli
USER app
WORKDIR /app
# Bind all interfaces in the container; platforms may override the port via
# the PORT environment variable. SQLite lives under /app/data — mount a
# persistent volume there (see docs/guides/deployment.md). PostgreSQL
# deployments set APP_DATABASE_KIND=postgres and DATABASE_URL instead.
ENV APP_BIND_ADDR=0.0.0.0:3000 \
    APP_SQLITE_PATH=/app/data/app.db
EXPOSE 3000
# No HEALTHCHECK: the slim image ships neither curl nor wget, and every
# target platform probes GET /health (liveness) and GET /ready (readiness)
# itself. Point those probes at port 3000 (or $PORT).
ENTRYPOINT ["/usr/local/bin/website"]
