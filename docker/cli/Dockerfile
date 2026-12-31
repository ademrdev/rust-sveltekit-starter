# CLI image: the `cli` binary only, as a one-off job image (migrations,
# seeding, notes operations) for environments that run jobs separately
# from the web service. The web image also contains `cli`; use this image
# when a platform wants a distinct job image with no HTTP surface.
#
# Build context is the repository root (Cargo workspace):
#   docker build -f docker/cli/Dockerfile -t rust-sveltekit-starter-cli .
# Shared stages are duplicated from docker/web/Dockerfile on purpose: each
# Dockerfile stays readable alone (see docs/decisions/0013).

# --- Stage 1: build the CLI binary (no web build needed) ---
FROM rust:1.101-slim AS rust
WORKDIR /app
COPY . .
RUN cargo build --release --locked -p cli

# --- Stage 2: minimal runtime ---
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /app app \
    && mkdir -p /app/data \
    && chown -R app:app /app
COPY --from=rust /app/target/release/cli /usr/local/bin/cli
USER app
WORKDIR /app
# SQLite default matches the web image, so a shared /app/data volume works
# for both. PostgreSQL deployments set APP_DATABASE_KIND=postgres and
# DATABASE_URL instead. No port is exposed: this is a job, not a service.
ENV APP_SQLITE_PATH=/app/data/app.db
ENTRYPOINT ["/usr/local/bin/cli"]
