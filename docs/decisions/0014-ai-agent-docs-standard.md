---
title: 0014. AI-agent documentation standard: short AGENTS.md, docs/ as project memory
kind: adr
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# 0014. AI-agent documentation standard: short AGENTS.md, docs/ as project memory

## Context

Development now routinely involves AI agents writing code. Humans
infer rules from example and structure; agents hallucinate without
explicit rules, and documenting every decision in code comments
pollutes the code. The repository itself must be the project's
external memory, portable between agents: switching from Agent A to
Agent B must not require re-tuning, because everything durable is
recoverable from the repo alone. Research:
`docs/research/ai-agent-docs-standard.md` — instruction files reliably
change behaviour but do not reliably improve correctness, so content
must be minimal, non-discoverable and verifiable, with enforcement in
CI rather than prose.

## Decision

- **Canonical short `AGENTS.md`** (≤180 lines): read-first protocol,
  non-negotiables, exact commands, checkable placement rules, docs
  protocol, ask-first triggers. Nested `crates/AGENTS.md` and
  `web/AGENTS.md` deltas (≤80 lines each). Thin vendor shims
  (`GEMINI.md`, `.github/muse-instructions.md`,
  `.cursor/rules/agents.mdc`) point at `AGENTS.md` and contain no
  rules; sync is checked in CI.
- **`docs/` layout**: `README.md` llms-style index (one line +
  read-when + status per doc), `state/current.md` handoff (rewritten,
  ≤100 lines), `decisions/` MADR-lite ADRs with rejected options,
  `specs/NNNN-feature/{spec,plan,tasks}.md`, `guides/`, `reference/`,
  `runbooks/`, `research/`, `templates/`. No `docs/memory/` dumping
  ground; design notes fold into specs (features) and decisions
  (architecture).
- **Common frontmatter** on every doc (title, kind, status, created,
  updated), CI-validated together with internal links, index
  completeness, shim sync and line budgets (`scripts/check-docs.py`).
  Architecture rules are likewise enforced (`scripts/check-architecture.py`),
  not left as prose.
- Same-change rule: code + tests + docs together; supersede ADRs,
  never silently edit accepted ones; stale/conflicting docs are
  reported, not silently resolved by picking one.

## Considered options

- `docs/adr/` + `design/` + `memory/` layout: rejected in favour of
  the researched standard layout, with `research/` kept.
- Vendor-native memory (per-agent auto-memory) as canonical:
  rejected; it strands knowledge when switching agents.
- Long exhaustive AGENTS.md: rejected on the evidence; detail belongs
  in `docs/`, linked from the short rulebook.

## Consequences

- A fresh agent can explain the architecture, run the gate and make a
  small change from the repo alone; validate periodically with that
  switching test.
- Confirmation: `just check-docs` and `just check-architecture` in
  CI; line budgets fail the build when always-read files bloat.
