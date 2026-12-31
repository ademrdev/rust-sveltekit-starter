---
title: Authentication: seams and the sanctioned pattern
kind: guide
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Authentication

The template ships auth-ready **seams**, not an auth system ([ADR 0006](../decisions/0006-auth-seams-not-auth-system.md)): no
user accounts, no password hashing, no sessions, no OAuth provider. This
document records the sanctioned pattern for when a project needs auth, so
it is implemented deliberately rather than improvised under deadline
pressure.

## The seams

1. **Actor in every command.** Application commands receive an explicit
   actor identity. The application layer never reaches into HTTP state,
   headers or cookies. Today the actor is a placeholder; when real users
   arrive, the placeholder becomes a real user ID and the application layer
   does not change.
2. **One extractor point.** The HTTP adapter
   (`crates/infrastructure/incoming/http-axum`) has a single documented
   authentication extractor. It resolves the request's credentials to an
   actor, or rejects with **401** in the standard RFC 9457
   `application/problem+json` shape (stable `code`, correlation ID). Every
   protected route goes through this one point — no per-handler auth
   checks scattered around.
3. **Authorisation stays in the application layer.** Authentication (who is
   this?) happens at the extractor; authorisation (may this actor do this?)
   is a use-case decision, tested without HTTP.

## The sanctioned pattern: server-side sessions

For first-party web auth, use server-side sessions:

- **Session cookie:** opaque random session ID in a cookie with
  `HttpOnly`, `Secure`, `SameSite=Lax` (or `Strict` where the UX allows),
  `Path=/`, and a sensible expiry. `HttpOnly` keeps the ID away from
  JavaScript; `Secure` keeps it off plaintext HTTP; `SameSite` is the first
  line against CSRF.
- **Server-side session store:** sessions live in the database (a table via
  a new outgoing adapter port, or the existing database adapter), so they
  are **revocable** — logout, password change and incident response
  actually invalidate them. Store a hash of the session ID, not the ID
  itself, so a database leak does not hand out live sessions.
- **Password hashing:** Argon2id with current OWASP parameters. Never
  plaintext, never a fast hash (SHA-256, MD5), never a home-grown scheme.
- **CSRF:** `SameSite` cookies plus, for state-changing requests, an
  anti-CSRF token or strict Origin/Referer checking. Same-origin relative
  `/api` paths (no CORS) already remove a class of mistakes — keep it that
  way.
- **Rate limiting and lockout** on login endpoints, generic error messages
  that do not reveal whether an account exists, and audit logging of auth
  events (never logging passwords, tokens or session IDs — rule six).

OAuth/OIDC provider choice (Google, GitHub, a company IdP) is per-project.
When used, it feeds the same seams: the provider callback establishes a
server-side session, and the extractor resolves it to an actor exactly as
password login does.

## Anti-patterns — do not do these

- **JWTs in `localStorage`/`sessionStorage`.** Any XSS becomes full account
  takeover, and tokens cannot be revoked before expiry. This is the single
  most common auth mistake in SPA templates; it is banned here.
- **JWTs as session replacement generally.** Stateless tokens trade away
  revocation for scaling properties this architecture does not need. If a
  future project genuinely needs token-based API access for third parties,
  that is a separate, documented decision (short-lived access tokens,
  rotating refresh tokens, server-side revocation) — not a default.
- **Rolling your own crypto or password storage.** Argon2id via a
  maintained crate, session IDs from a CSPRNG, constant-time comparisons
  where secrets are compared.
- **Auth checks in the frontend as security.** Hiding a button is UX. The
  API enforces; the frontend merely reflects.
- **Long-lived, non-revocable credentials** of any kind, and secrets in
  logs, URLs or error responses.

## Adding auth to a generated project

1. Add user/session persistence behind a domain port/repository in the chosen
   database adapter (new tables, forward-only migration).
2. Implement login/logout/register use cases in `application/use_cases/`,
   returning an actor.
3. Wire the HTTP extractor to resolve the session cookie to that actor;
   unauthenticated requests to protected routes get 401 problem+json.
4. Replace the placeholder actor in existing commands with the real one;
   add authorisation checks in use cases where ownership matters.
5. Tests: extractor rejects absent/expired/revoked sessions; login rate
   limiting; authorisation denies another user's resources; session cookie
   flags pinned by a test so they cannot regress silently.
