---
title: 0004. Environment-only configuration
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0004. Environment-only configuration


## Context

Deployment targets (Fly, InstaBox, Docker, VPS, Kubernetes) inject
environment variables natively. Config files need mounting, merging layers
(figment/config crate) add precedence puzzles, and configuration read deep
inside the codebase makes tests depend on process state.

## Decision

Environment variables only in production; no config files, no merging
library. A small hand-rolled loader in `crates/config` parses env vars into
typed structs, used only by the binaries (composition roots). Domain and
application never read the environment; adapters receive typed settings
structs, so tests construct structs directly. Startup validation reports
all problems at once and exits cleanly. Safe defaults exist for local
development only (bind `127.0.0.1:3000`, SQLite path); secrets and
production values have no defaults and fail fast. Variables carry the
`APP_` prefix except `DATABASE_URL` (ecosystem convention); `PORT`
overrides the bind port for platforms that assign one. `.env.example` is
committed and documented; `.env` is gitignored/dockerignored and loaded for
local development only. Secrets sit in a redacted-`Debug` wrapper type, and
`/api/config` exposes a separate allowlisted public struct, never the real
config serialised wholesale.

## Consequences

- The same image runs unchanged everywhere; configuration is visible in one
  place (`.env.example` / README table).
- Deeply nested settings would be awkward. Revisit only if a real project
  grows dozens of them (YAGNI); typed structs make that migration painless.
- Every new setting must be added to the loader, `.env.example` and the
  README table together, or it does not exist.
