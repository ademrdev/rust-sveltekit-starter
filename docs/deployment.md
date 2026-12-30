# Deployment

One image, every platform. The `Dockerfile` builds the SvelteKit frontend,
embeds it in the Rust `website` binary, and produces a minimal non-root
runtime image that also contains the `cli` binary. No platform files are
baked into the template — the recipes below are copy-and-adjust starting
points, not guesses committed to your repository.

Two rules hold on every platform:

1. **Migrations are explicit.** Deploying a new image never migrates. Run
   `/usr/local/bin/cli migrate` in the deployed environment as its own step;
   until then the website reports not-ready on `GET /ready`. Order: deploy
   image, run migrate, then shift traffic (or accept brief not-ready while
   the platform health-checks). Schema changes must stay compatible with
   the previously running code until the contract step — see ADR 0007
   (expand-and-contract).
2. **Configuration is environment variables.** Nothing to mount, nothing to
   template. Secrets go through the platform's secret store, never into an
   image or a committed file.

## Environment variables

| Variable | Default in image | Notes |
| --- | --- | --- |
| `APP_BIND_ADDR` | `0.0.0.0:3000` | Bind address. |
| `PORT` | — | Overrides the bind port when the platform assigns one. |
| `APP_NAME` | project name | Display name via `/api/config`. |
| `APP_ENV` | `development` | Set to `production` when deploying. |
| `APP_LOG_LEVEL` | `info` | Structured logs go to stdout. |
| `APP_DATABASE_KIND` | `sqlite` | `sqlite` or `postgres`. |
| `APP_SQLITE_PATH` | `/app/data/app.db` | Mount a persistent volume at `/app/data`. |
| `DATABASE_URL` | — | Required for PostgreSQL; treat as a secret. |

Health probes: `GET /health` for liveness, `GET /ready` for readiness
(readiness fails while migrations are pending — that is the signal to run
them). The image has no Docker `HEALTHCHECK` because the slim runtime ships
neither curl nor wget; every platform below probes HTTP itself. Shutdown is
graceful on SIGTERM.

## Publishing the image

Pushing a `v*` tag runs `.github/workflows/release.yml`, which builds the
image and pushes it to GHCR as `ghcr.io/<owner>/<repo>:<tag>` and `:latest`.
Publishing is not deploying: nothing rolls out automatically. Deploy a
specific tag, not `latest`, so rollbacks are a redeploy of the previous tag.

## Fly.io

```toml
# fly.toml — copy, rename, adjust region and sizes.
app = "your-app-name"
primary_region = "sin"

[build]
  dockerfile = "Dockerfile"

[env]
  APP_ENV = "production"
  APP_BIND_ADDR = "0.0.0.0:8080"

[http_service]
  internal_port = 8080
  force_https = true
  auto_stop_machines = "off"   # SQLite: exactly one machine, always on
  auto_start_machines = true
  min_machines_running = 1

  [[http_service.checks]]
    grace_period = "10s"
    interval = "30s"
    method = "GET"
    path = "/health"
    timeout = "5s"

# SQLite only: persistent volume for /app/data.
[[mounts]]
  source = "app_data"
  destination = "/app/data"

[[vm]]
  size = "shared-cpu-1x"
  memory = "512mb"
```

```sh
fly launch --no-deploy          # creates the app; keep the fly.toml above
fly volumes create app_data --size 1 --region sin   # SQLite only
fly deploy
fly ssh console -C "/usr/local/bin/cli migrate"     # explicit migration step
```

For PostgreSQL, drop the volume mount and the single-machine settings, set
`APP_DATABASE_KIND=postgres`, and provide `DATABASE_URL` as a secret
(`fly secrets set DATABASE_URL=...`, or attach Fly Postgres / an external
provider). Multiple machines are then fine.

Do not use a `release_command` that migrates against a volume-backed SQLite
database from a separate machine — the volume is attached to the app
machine. The `fly ssh console` step above runs where the volume lives.

## InstaBox

InstaBox runs the same container image; there is nothing platform-specific
to build.

1. Push a release tag so the image exists in GHCR (or build locally with
   `just docker-build` and push to your registry of choice).
2. Create the machine/container from that image, exposing port 3000.
3. Set environment variables: `APP_ENV=production`, plus either a
   persistent volume mounted at `/app/data` (SQLite) or
   `APP_DATABASE_KIND=postgres` with `DATABASE_URL` as a secret.
4. Point the health check at `GET /health` on port 3000.
5. After each deploy, run the migration step in the container:
   `/usr/local/bin/cli migrate`.

## Plain VPS with Docker

```sh
# On the server, once:
docker volume create app-data

# Each deploy (pin a real tag):
docker pull ghcr.io/<owner>/<repo>:v1.2.3
docker run --rm -v app-data:/app/data \
  -e APP_ENV=production \
  ghcr.io/<owner>/<repo>:v1.2.3 /usr/local/bin/cli migrate
docker rm -f app || true
docker run -d --name app --restart unless-stopped \
  -p 127.0.0.1:3000:3000 \
  -v app-data:/app/data \
  -e APP_ENV=production \
  ghcr.io/<owner>/<repo>:v1.2.3
```

Put a reverse proxy (Caddy or Nginx) in front for TLS and bind the
container to localhost as above, so only the proxy is public. For
PostgreSQL, replace the volume with `APP_DATABASE_KIND=postgres` and a
`DATABASE_URL` pointing at your database; keep the database off the public
internet.

`docker-compose.yml` in this repository is for local PostgreSQL
development only. It is not the production mechanism, on a VPS or anywhere
else.

## SQLite in production, honestly

- **Persistent volume, always.** Without one, the database dies with the
  container. Mount it at `/app/data`.
- **Exactly one instance.** SQLite is a single-writer file database. No
  horizontal scaling, no rolling deploys with two writers; expect a brief
  restart gap on deploy, or move to PostgreSQL.
- **Backups are your job.** A volume is not a backup. The sanctioned
  pattern is Litestream-style continuous replication to object storage
  (not baked in — add it when the data matters), or at minimum scheduled
  `sqlite3 .backup` snapshots copied off the machine. Test a restore
  before you need one.
- **Rollback** is redeploying the previous image tag plus, if a migration
  was destructive, restoring the backup. Migrations are forward-only
  (ADR 0007).

## PostgreSQL in production

- `DATABASE_URL` is a secret: platform secret store only, TLS where the
  provider supports it, least-privilege database user.
- Migrations run the same explicit way (`cli migrate` in the deployed
  environment, or a one-off job with the same image and env).
- Backups, point-in-time recovery and connection limits are the provider's
  or your DBA hat's problem — check both before launch, not after.
- Multiple app instances are fine; keep schema changes expand-and-contract
  so old and new code can run side by side during a rollout.
