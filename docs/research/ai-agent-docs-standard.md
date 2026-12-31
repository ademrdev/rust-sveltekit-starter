---
title: Research: AI-agent-ready repository documentation
kind: research
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Research: AI-agent-ready repository documentation

Summary of the 2026-12-31 research report (full text held outside the
repo). Question: what documentation standard makes a repo work well
with AI agents and portable between them?

## Findings that shaped decisions

- Make `AGENTS.md` the single canonical, short, checkable rule file;
  make `docs/` the token-efficient memory (index + current state +
  decisions + specs), loaded progressively, not all upfront; enforce
  hard rules with linters/tests/CI, not prose.
- Effectiveness evidence conflicts: instruction files reliably change
  behaviour (agents follow them, explore/test more) but do not
  reliably improve correctness, and long files cost tokens and
  adherence. Design for minimal, non-discoverable, verifiable content
  only (~180-line root budget), and measure with a switching test.
- Thin vendor shims only where a surface does not read `AGENTS.md`
  (Copilot chat surfaces, Gemini default, Cursor rules); generated or
  CI-checked, never hand-duplicated.
- `docs/README.md` as llms.txt-style index (one line + read-when per
  doc); `docs/state/current.md` as rewritten handoff; MADR-lite ADRs
  with rejected options and confirmation; specs separate what/why
  from how. Frontmatter, links, index completeness and shim sync are
  CI-checked.
- Portability: plain Markdown in the repo is canonical; per-vendor
  auto-memory is never canonical. Durable learnings are promoted into
  the repo in the same change.

## Applied in

ADR [0014](../decisions/0014-ai-agent-docs-standard.md);
`AGENTS.md`; `scripts/check-docs.py`.
