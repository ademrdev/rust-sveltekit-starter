---
title: 0006. Auth seams, not an auth system
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0006. Auth seams, not an auth system


## Context

Auth needs vary wildly per project — none, single admin, full user
accounts, OAuth, SSO. A baked-in account/session system is either ripped
out (wasted, and risky to rip out) or kept and bent into shapes it was not
designed for. But auth retrofitted without seams means threading identity
through every layer after the fact.

## Decision

Ship auth-ready seams, no auth system: no user accounts, password hashing,
sessions or OAuth provider in the template.

- The application layer receives an explicit actor identity in its commands,
  never reaching into HTTP state. Today's placeholder actor becomes a real
  user later without application changes.
- The HTTP adapter has one documented authentication extractor point,
  returning 401 in the problem+json shape when authentication is absent.
- ../guides/authentication.md records the sanctioned pattern for projects that
  need auth: server-side sessions with HttpOnly, Secure, SameSite cookies
  (revocable), Argon2id password hashing, explicit warning against JWTs in
  localStorage. OAuth provider choice stays per-project.

## Consequences

- Projects without auth carry no auth code; projects with auth have exactly
  one place to implement it and an actor already flowing through commands.
- The template cannot be deployed as a multi-user product as-is; that is
  deliberate, and the sanctioned pattern is documented rather than improvised
  under deadline pressure.
