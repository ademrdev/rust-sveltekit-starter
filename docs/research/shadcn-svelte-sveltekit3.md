---
title: Research: shadcn-svelte support for SvelteKit 3
kind: research
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Research: shadcn-svelte support for SvelteKit 3

Summary of the 2026-12-31 research report (full text held outside the
repo). Question: can the template ship real CLI-installed
shadcn-svelte components on SvelteKit 3?

## Findings that shaped decisions

- Yes in practice, but support is partial and undocumented. CLI
  `shadcn-svelte@1.8.2` (2026-11-25) auto-detects SvelteKit 3's `#lib`
  subpath alias during `init`; downstream Kit 3 projects use it
  successfully. Official docs still describe a Kit 2-style setup
  (`$lib`, `svelte.config.js`) and state no Kit version.
- Known breakage: `add` can fail with `File '$app/tsconfig' not found`
  because generated files are removed/ stale; running
  `svelte-kit sync` before `add` is the workaround. A comprehensive
  Kit 3 CLI fix was closed unmerged, so do not wait for official
  support — install now with explicit `#lib` alias flags.
- The four example components (button/input/textarea/card) need no
  bits-ui and no lucide; only button needs `tailwind-variants`
  (pinned `^3.2.2`); all need the `cn` utils (the `cn` package
  replaces clsx + tailwind-merge).
- Manual registry installation is a viable fallback if the CLI lags.

## Applied in

ADR [0013](../decisions/0013-adapter-web-docker-structure.md);
`docs/guides/shadcn-svelte.md` (caveats and exact workflow).
