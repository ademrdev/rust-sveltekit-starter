# Documentation index

> Project memory for humans and AI agents. Read this index, then only
> the documents whose "read when" matches your task. Rules live in
> `AGENTS.md` at the repository root; this index is the map.

## State

- [Current state](state/current.md): Handoff: done, in progress, next, gaps — read when: starting any task. Status: current.

## Decisions (ADRs)

- [0001. Hexagonal architecture](decisions/0001-hexagonal-architecture.md): Hexagonal architecture, dependencies point inwards (amended by 0010/0012/0013) — read when: touching layer boundaries. Status: accepted.
- [0002. SQLite and PostgreSQL as selectable examples](decisions/0002-sqlite-and-postgres-selectable-examples.md): SQLite + PostgreSQL as selectable paired examples via Relora — read when: choosing/removing a database. Status: accepted.
- [0003. SvelteKit static SPA embedded in the Rust binary](decisions/0003-sveltekit-static-embedded-spa.md): SvelteKit static SPA embedded in the Rust binary — read when: touching web build/serving. Status: accepted.
- [0004. Environment-only configuration](decisions/0004-environment-only-configuration.md): Environment-only configuration, typed structs, bins only — read when: adding a setting. Status: accepted.
- [0005. Typed errors inside, problem+json at the boundary](decisions/0005-error-handling-problem-json.md): Typed errors inside, problem+json at the boundary (amended by 0011) — read when: touching error handling. Status: accepted.
- [0006. Auth seams, not an auth system](decisions/0006-auth-seams-not-auth-system.md): Auth seams, not an auth system — read when: adding authentication. Status: accepted.
- [0007. Explicit, forward-only migrations](decisions/0007-explicit-forward-only-migrations.md): Explicit, forward-only migrations — read when: changing schema. Status: accepted.
- [0008. ts-rs generated types over OpenAPI (for now)](decisions/0008-ts-rs-over-openapi.md): ts-rs generated types over OpenAPI (for now) — read when: changing API DTOs. Status: accepted.
- [0009. Observability via tracing, no OpenTelemetry exporter yet](decisions/0009-observability-without-otel-exporter.md): Observability via tracing, no OTel exporter yet — read when: touching logging/tracing. Status: accepted.
- [0010. Business ports and repositories in domain, BoxFuture returns](decisions/0010-ports-in-domain-boxfuture.md): Business ports/repositories in domain, BoxFuture, no async-trait — read when: adding a port/repository/use case. Status: accepted.
- [0011. Port and repository error types are owned by domain](decisions/0011-port-error-ownership.md): Port/repository error types owned by domain, three vocabularies — read when: touching port errors. Status: accepted.
- [0012. Operational ports in application; config and binaries are wiring only](decisions/0012-operational-ports-in-application.md): Operational ports in application; config/bins wiring only — read when: touching migrations/readiness/config/bins. Status: accepted.
- [0013. Grouped adapter internals, feature-grouped web, per-target docker/](decisions/0013-adapter-web-docker-structure.md): Grouped adapters, feature-grouped web, per-target docker/ — read when: placing files in adapters/web/docker. Status: accepted.
- [0014. AI-agent documentation standard: short AGENTS.md, docs/ as project memory](decisions/0014-ai-agent-docs-standard.md): AI-agent docs standard: short AGENTS.md, docs/ as memory — read when: changing docs or agent rules. Status: accepted.

## Specs

- [Plan 0001: Template restructure](specs/0001-template-restructure/plan.md): Restructure plan: workstreams, contracts, risks — read when: understanding how the restructure was done. Status: implemented.
- [Spec 0001: Template restructure (hexagonal audit)](specs/0001-template-restructure/spec.md): Restructure spec: problem, goals, acceptance criteria — read when: understanding why the tree looks like this. Status: implemented.
- [Tasks 0001: Template restructure](specs/0001-template-restructure/tasks.md): Restructure task checklist and verification status — read when: checking restructure completeness. Status: implemented.

## Guides

- [Adding a feature (vertical slice)](guides/adding-a-feature.md): Vertical-slice walkthrough, domain to web — read when: adding a feature. Status: accepted.
- [Authentication: seams and the sanctioned pattern](guides/authentication.md): Auth seams and the sanctioned session pattern — read when: adding authentication. Status: accepted.
- [Deployment](guides/deployment.md): Images, env vars, Fly/InstaBox/VPS recipes, SQLite honesty — read when: deploying. Status: accepted.
- [shadcn-svelte on SvelteKit 3: workflow and caveats](guides/shadcn-svelte.md): shadcn-svelte CLI workflow and SvelteKit 3 caveats — read when: adding a UI component. Status: accepted.
- [Unit of Work: the sanctioned pattern when atomic ports are not enough](guides/unit-of-work.md): Atomic ports first; sanctioned Unit of Work pattern with code — read when: cross-repository atomicity. Status: accepted.

## Reference

- [Architecture reference: crate map and dependency rules](reference/architecture.md): Crate map, dependency graph and allowlist rules — read when: placing code or adding a crate. Status: accepted.
- [Configuration reference: environment variables](reference/configuration.md): Environment variable table and rules — read when: adding/reading a setting. Status: accepted.

## Research

- [Research: AI-agent-ready repository documentation](research/ai-agent-docs-standard.md): Research summary behind the docs standard — read when: changing docs/agent rules. Status: accepted.
- [Research: Hexagonal architecture audit](research/hexagonal-architecture.md): Research summary behind the hexagonal audit — read when: questioning layer placement. Status: accepted.
- [Research: Port/repository error ownership in Rust](research/port-error-ownership.md): Research summary behind error ownership — read when: questioning error placement. Status: accepted.
- [Research: shadcn-svelte support for SvelteKit 3](research/shadcn-svelte-sveltekit3.md): Research summary: shadcn-svelte CLI on SvelteKit 3 — read when: UI component tooling breaks. Status: accepted.

## Runbooks

- [Runbook: database migrations](runbooks/database-migrations.md): Writing, applying and verifying migrations — read when: changing or applying schema. Status: accepted.
- [Runbook: release](runbooks/release.md): Tagging, publishing both images, rollback — read when: cutting a release. Status: accepted.

## Templates

- [Template: ADR (decision record)](templates/adr.md): ADR template (MADR-lite) — read when: recording a decision. Status: template.
- [Template: guide (how-to)](templates/guide.md): Guide template — read when: writing a how-to. Status: template.
- [Template: research summary](templates/research.md): Research summary template — read when: recording research. Status: template.
- [Template: feature spec](templates/spec.md): Feature spec/plan/tasks template — read when: specifying a feature. Status: template.
