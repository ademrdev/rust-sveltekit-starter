---
title: Configuration reference: environment variables
kind: reference
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Configuration reference: environment variables

Environment variables only in production — no config files, no merging
library (ADR [0004](../decisions/0004-environment-only-configuration.md)).
`.env.example` at the repository root is the committed, documented
list; copy it to `.env` for local development only (`.env` is
gitignored/dockerignored). `crates/config` parses variables into typed
structs, used only by the binaries; startup validation reports all
problems at once and exits cleanly. Secrets have no defaults and fail
fast; secret values sit in a redacted-`Debug` wrapper and are never
logged. `GET /api/config` exposes a separate allowlisted public
struct — never the real config.

| Variable | Default | Meaning |
| --- | --- | --- |
| `APP_NAME` | project name | Display name, exposed via `/api/config`. |
| `APP_ENV` | `development` | Environment name; `seed` refuses `production`. |
| `APP_BIND_ADDR` | `127.0.0.1:3000` | Website bind address. Docker image sets `0.0.0.0:3000`. |
| `PORT` | — | Platform-assigned port; overrides the port in `APP_BIND_ADDR`. |
| `APP_LOG_LEVEL` | `info` | Log filter: trace/debug/info/warn/error/off. |
| `APP_DATABASE_KIND` | `sqlite` | `sqlite` or `postgres`; selects adapter wiring while both examples ship. |
| `APP_SQLITE_PATH` | `data/app.db` | SQLite file (image: `/app/data/app.db`, mount a volume). |
| `DATABASE_URL` | — | PostgreSQL connection string; required for postgres, secret, no default. The one variable without the `APP_` prefix. |

Adding a setting means adding it to the loader, `.env.example`, this
table and the README table together — or it does not exist.
