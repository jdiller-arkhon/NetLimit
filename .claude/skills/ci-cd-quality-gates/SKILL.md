---
name: ci-cd-quality-gates
description: Set up CI/CD with enforced quality gates — install with frozen lockfile, typecheck, lint, format check, unit/integration tests, build, e2e on preview, security scans, required status checks, caching, and release/changelog automation. Use when creating or editing GitHub Actions workflows (or other CI), setting branch protection, speeding up CI, adding release automation, or when a project has no CI.
---

# CI/CD Quality Gates

## Purpose
No change reaches main or production without passing the same automated bar, quickly.

## Procedure
1. **Pipeline stages** (fail fast, parallelize independent jobs): install (frozen lockfile, cached) → typecheck ‖ lint+format check ‖ unit/integration tests → build → e2e against preview/ephemeral env → deploy. Template: [ci.yml](ci.yml).
2. **Required checks** via branch protection/rulesets on main: all gates + at least one review; disallow force-push.
3. **Determinism**: pinned Node via `.nvmrc`/`packageManager` field + corepack; `--frozen-lockfile`; seeded test data; services (Postgres) as CI containers.
4. **Security**: pin third-party actions to commit SHAs; minimal `permissions:` (default `contents: read`); OIDC to cloud instead of long-lived keys; secret scanning; dependency audit; CodeQL or equivalent for SAST.
5. **Speed**: cache package store and build caches (Turborepo remote cache, `.next/cache`); run affected-only in monorepos; shard Playwright; target < 10 min PR feedback.
6. **Artifacts**: upload Playwright traces/reports on failure.
7. **Releases**: Conventional Commits → automated versioning & changelog (Changesets for packages/monorepos, release-please or semantic-release for apps/libs). Tag releases; deploy from main with rollback (see `cloud-infra-and-deployment`).

## Don't
- No `continue-on-error` on gates; no secrets in logs; no `pull_request_target` with checkout of untrusted code; no unpinned `@main` actions.

## Verification checklist
- [ ] All gates run on PR and are required
- [ ] Actions pinned to SHAs; permissions minimal
- [ ] CI green on a clean run; failure artifacts available
- [ ] Release/changelog process documented

## Common failure modes
- Flaky e2e normalized as "just rerun"; CI that differs from local scripts; cache keys missing lockfile hash.

Last verified: 2026-11-29 — Sources: docs.github.com/actions (security hardening, permissions, OIDC); github.com/actions/setup-node; changesets docs (github.com/changesets/changesets); playwright.dev/docs/ci. Action major versions in template not re-verified today — check each action's releases and pin SHAs.
