---
title: 0008. ts-rs generated types over OpenAPI (for now)
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0008. ts-rs generated types over OpenAPI (for now)


## Context

The SvelteKit frontend needs TypeScript types that match the Rust API DTOs.
Hand-written duplicates drift silently. OpenAPI (utoipa +
openapi-typescript/openapi-fetch) is the full solution — spec, generated
client, external consumers — but it is real machinery: annotations on every
handler, a spec to keep truthful, codegen in the build.

## Decision

Generate TypeScript types from the Rust boundary DTOs with ts-rs
(`just gen-types`), commit the output under `web/src/lib/api/generated/`,
and call the API through a hand-written typed fetch wrapper. CI regenerates
the types and fails on drift, so the committed types cannot silently
diverge from the DTOs. DTOs live in the incoming HTTP adapter; domain types
are never exposed as API shapes directly.

## Consequences

- Type safety across the boundary with almost no machinery, which fits a
  first-party frontend talking to its own API.
- No published API spec and no generated client; external consumers would
  have nothing to integrate against.
- **Upgrade trigger:** when the API becomes public, gains external
  consumers, or grows beyond roughly 15 endpoints, move to OpenAPI (utoipa
  on the Rust side, openapi-typescript/openapi-fetch on the web side) and
  supersede this ADR. Until then, OpenAPI would be speculative machinery
  (YAGNI).
