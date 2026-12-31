---
title: Research: Hexagonal architecture audit
kind: research
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Research: Hexagonal architecture audit

Summary of the 2026-12-30 research report (full text held outside the
repo; this summary is the durable in-repo record). Sources were web
index/page fetch, primary text Cockburn & Garrido de Paz.

## Findings that shaped decisions

- Cockburn prescribes only an inside/outside boundary: the app defines
  technology-neutral ports for every external interaction, has no
  source-code dependencies on actors/technologies, and adapters connect
  actors to ports. A configurator/composition root (outside the
  pattern) wires concrete adapters. Everything else — domain vs
  application layers, use cases, repository-per-aggregate,
  transaction boundaries — is Clean/Onion/DDD interpretation layered
  inside that boundary.
- Audit in two tiers: (A) pattern violations (dependency direction,
  port ownership, technology leakage) and (B) interpretation choices,
  which must be consistent and documented rather than "correct".
- Port placement (domain vs application) is genuinely contested:
  Hombergs puts all ports in application; DDD/Vernon puts repository
  interfaces beside aggregates in domain. Both satisfy Cockburn. The
  template chose domain (ADR 0010) and guards the known failure mode
  (driving adapters bypassing use cases) with placement rules + CI.
- Crates-as-layers lets Cargo enforce direction. Adapters never depend
  on each other; only composition roots depend on adapters; config is
  read only in the root and handed in as typed values.
- Clock/ID generation, env access and serde in the core are the
  classic hidden-dependency leaks; all are grep-checkable, hence the
  banned-pattern list in `scripts/check-architecture.py`.
- Transactions: atomic port methods keep the transaction inside the
  adapter; threading driver transaction types through ports is the
  violation to avoid (see `docs/guides/unit-of-work.md`).

## Applied in

ADRs [0001](../decisions/0001-hexagonal-architecture.md),
[0010](../decisions/0010-ports-in-domain-boxfuture.md),
[0012](../decisions/0012-operational-ports-in-application.md),
[0013](../decisions/0013-adapter-web-docker-structure.md);
`docs/reference/architecture.md`.
