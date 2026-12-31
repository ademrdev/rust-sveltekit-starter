---
title: shadcn-svelte on SvelteKit 3: workflow and caveats
kind: guide
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# shadcn-svelte on SvelteKit 3: workflow and caveats

Components in `web/src/lib/components/ui/` are real shadcn-svelte
components installed with the CLI — never hand-written imitations, so
adding the next component produces a consistent result. Only install
components actually used (minimal set, YAGNI). Background:
`docs/research/shadcn-svelte-sveltekit3.md`.

## Adding a component

From `web/`:

```sh
pnpm exec svelte-kit sync          # always first (see caveats)
pnpm dlx shadcn-svelte@latest add button
```

Then verify `components.json` aliases still point at the `#lib`
paths, run `just check-web` from the repository root, and commit the
component, `components.json` changes and lockfile together.

## Caveats (SvelteKit 3, verified 2026-12-31)

- **Support is partial and undocumented.** CLI `shadcn-svelte@1.8.2`
  auto-detects Kit 3's `#lib` subpath alias during `init`, but the
  official docs still describe a Kit 2-style `$lib` setup. Pass
  explicit `#lib` alias flags on `init`
  (`--lib-alias`, `--components-alias`, `--utils-alias`,
  `--hooks-alias`, `--ui-alias`) instead of trusting detection.
- **`$app/tsconfig` sync failure.** `add` can fail with
  `File '$app/tsconfig' not found` when generated files are stale or
  were pruned as extraneous. Fix: `pnpm exec svelte-kit sync`, retry.
- **Verify `components.json` after init/add.** Aliases, CSS path and
  base colour in the file are the CLI's source of truth; a wrong
  alias silently installs into the wrong tree.
- **Pin `tailwind-variants` `^3.2.2`** (button's dependency) and keep
  the `cn` package (it replaces clsx + tailwind-merge). The example
  components (button/input/textarea/card) need no bits-ui/lucide;
  other components may pull them in — that is a dependency decision,
  ask first per `AGENTS.md`.
- **Init overwrites the global CSS file.** Back up `layout.css`
  customisations before re-running `init`; prefer `add` afterwards.
- If the CLI lags a future Kit release, manual registry installation
  (copy component source + deps from the registry) is the documented
  fallback — record it in `docs/state/current.md` if used.
