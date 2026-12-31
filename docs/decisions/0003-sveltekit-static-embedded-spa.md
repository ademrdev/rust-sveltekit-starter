---
title: 0003. SvelteKit static SPA embedded in the Rust binary
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0003. SvelteKit static SPA embedded in the Rust binary


## Context

The frontend needs a modern component framework, but a separate Node server
in production doubles the deployment surface (two processes, CORS, proxying,
version skew between frontend and API). The projects this template targets
do not need server-side rendering for SEO or first paint.

## Decision

SvelteKit with adapter-static in SPA mode (`200.html` fallback, SSR off,
`trailingSlash: 'never'`, strict, precompress), living in root `web/` as a
peer of the Rust workspace. The static build (`web/build`) is embedded into
the website binary with rust-embed behind the `embed-web` Cargo feature, so
backend tests and Clippy never require a web build. A hand-written, tested
Axum handler serves assets: unknown `/api` paths return JSON 404; the SPA
fallback applies only to GET/HEAD HTML-accepting non-asset paths; immutable
caching only for `/_app/immutable/*`; no-cache plus ETag for the shell;
precompressed asset negotiation, never stacked with compression middleware
on static files.

Supporting choices: shadcn-svelte on Tailwind v4 (minimal components only),
pnpm pinned via `packageManager` with frozen-lockfile installs, ESLint +
Prettier (not Biome while its Svelte support is experimental), strict
TypeScript beyond `strict: true` with svelte-check in CI, Vitest for unit
tests, Playwright against the real website binary, Vite `/api` dev proxy,
relative `/api` paths everywhere (no CORS), and runtime configuration from
`GET /api/config` because static build-time variables cannot vary per
deployment.

## Consequences

- One binary deploys everything; frontend and API can never skew.
- No SSR: if a project needs SEO-critical server rendering, this template's
  web side is the wrong starting point and should be replaced deliberately.
- Deep links depend on the SPA fallback handler being correct; it is tested,
  including a deep-link-reload end-to-end test.
- SvelteKit 3 is young (shipped 2026-10-01): exact versions are pinned and
  plugin churn should be expected.
