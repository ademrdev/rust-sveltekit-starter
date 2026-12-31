---
title: Adding a feature (vertical slice)
kind: guide
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Adding a feature (vertical slice)

Work inside-out; each step is testable before the next exists. The
notes slice is the worked example — copy its shape, then delete it
when your first real feature replaces it.

1. **Domain** (`crates/domain/src/`): entity in `entities/`, value
   objects in `values/`, invariant errors in `errors/`, events in
   `events/` if needed. Repository trait in `repositories/` (stores/
   retrieves domain objects) or port in `ports/` (acts on the outside
   world), one per file, returning `BoxFuture`, with its error type
   beside the trait. Unit tests beside each file.
2. **Application** (`crates/application/src/`): one use case per file
   in `use_cases/`, input/output DTOs in `dtos/`, explicit actor
   parameter, authorisation decided here. Test with fake
   repositories/ports; map port errors into `AppError` with context.
3. **Outgoing adapters**: implement the repository/port in each
   database adapter you keep (`repositories/`, private `records/`,
   forward-only migration in `migrations/`). Map driver errors into
   the port error vocabulary. Run the shared conformance suite.
4. **Incoming adapters**: HTTP route in
   `incoming/http-axum/src/routes/<resource>/` (wire DTOs in
   `types/`, problem+json mapping, auth extractor), CLI command in
   `incoming/cli-clap/src/commands/` if the operation belongs there.
   Same snake_case operation name as the use case.
5. **Types**: `just gen-types` after DTO changes; commit the
   generated TypeScript.
6. **Web**: feature folder `web/src/lib/features/<feature>/`
   (components/api/types), thin route composing it, shadcn-svelte
   components via the CLI only (`docs/guides/shadcn-svelte.md`).
7. **Docs in the same change**: ADR if a decision was made, spec if
   the feature is non-trivial, index line for any new doc,
   `docs/state/current.md` at handoff.
8. **Verify**: `just check`, `just check-web`, `just e2e`; migrate
   fresh on your database (`just migrate`) before calling it done.
