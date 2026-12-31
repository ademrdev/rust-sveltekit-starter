---
title: Research: Port/repository error ownership in Rust
kind: research
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Research: Port/repository error ownership in Rust

Summary of the 2026-12-31 research report (full text held outside the
repo). Question: if port/repository traits live in domain, who owns
their error types?

## Findings that shaped decisions

- No canonical text (Cockburn, Hombergs, Vernon, Martin) prescribes an
  error-ownership rule; it follows from dependency direction: the
  error type is part of the trait's signature, so it must be owned by
  the trait's crate or one below it. Traits in domain + errors in
  application is a Cargo cycle; associated types, `Box<dyn Error>` and
  shared crates each cost more than they save here.
- Consensus: adapters translate driver errors at the boundary; driver,
  SQL and HTTP vocabulary never crosses a port; `find_*` returning
  `Option` vs must-exist operations returning `NotFound` is a semantic
  choice the port must make explicit.
- Contested: whether infrastructure failure (`Unavailable`) may be
  named inside the hexagon at all; one mega-error vs split
  vocabularies; `#[non_exhaustive]` on internal errors (recommended:
  no — exhaustiveness is the point inside a workspace).
- Recommendation adopted: three vocabularies — invariant errors,
  port-contract errors beside the traits, and application `AppError`
  adding context (ADR 0011).

## Applied in

ADR [0011](../decisions/0011-port-error-ownership.md),
[0005](../decisions/0005-error-handling-problem-json.md) (amended).
