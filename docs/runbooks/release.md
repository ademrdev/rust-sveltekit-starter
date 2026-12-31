---
title: Runbook: release
kind: runbook
status: accepted
created: 2026-12-31
updated: 2026-12-31
---

# Runbook: release

Publishing is not deploying. A release publishes images; deploying
them is a deliberate, separate act
(`docs/guides/deployment.md`).

## Steps

1. Confirm `main` is green in CI (rust, web, database, e2e,
   docs/architecture jobs) and `docs/state/current.md` is current.
2. Update `CHANGELOG.md`: move Unreleased entries under the new
   version heading with the date; call out breaking changes and
   migration notes for generated projects explicitly.
3. Tag and push: `git tag vX.Y.Z && git push origin vX.Y.Z`.
4. `.github/workflows/release.yml` builds and pushes both images to
   GHCR: `ghcr.io/<owner>/<repo>:vX.Y.Z` (+`:latest`, web) and
   `ghcr.io/<owner>/<repo>-cli:vX.Y.Z` (+`:latest`, cli). Verify the
   workflow run succeeded and both tags exist.
5. Deploy the specific tag (never `latest`) per platform recipe, run
   `/usr/local/bin/cli migrate` in the deployed environment, then
   check `GET /health` and `GET /ready`.

## Rollback

Redeploy the previous image tag. Migrations are forward-only: if a
migration was destructive, restore from backup or ship a new forward
migration (ADR
[0007](../decisions/0007-explicit-forward-only-migrations.md)).
Generated projects do not receive template updates; a template
release is an announcement, not an upgrade pushed to them.
