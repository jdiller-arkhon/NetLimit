---
name: testing-strategy
description: Decide what to test at which level and write reliable tests — unit/integration with Vitest, component tests with Testing Library, end-to-end with Playwright, fixtures and factories, test databases, mocking at boundaries (MSW), test-first for bug fixes and logic, and diagnosing flaky tests. Use when adding features, fixing bugs, setting up a test stack, writing or reviewing tests, or when tests are slow or flaky.
---

# Testing Strategy

## Purpose
Maximum confidence per minute of test runtime and per line of test maintenance.

## Procedure
1. **Pick the level** ([levels.md](levels.md)): pure logic → unit; modules with DB/IO → integration (real Postgres, not mocks); critical user journeys → Playwright e2e (few, high value); components with logic → Testing Library. Async Server Components are best covered by e2e.
2. **Test behavior, not implementation**: assert outputs/visible results; query by role/label (`getByRole`) not test IDs/classes.
3. **Test-first** for bug fixes (always: failing regression test first) and for well-specified logic. Spike-then-test is fine for exploratory UI.
4. **Data**: factories with sensible defaults + overrides; each test creates what it needs; isolate via transactions rolled back or per-test schemas; seed only reference data.
5. **Mock at the boundary only**: third-party HTTP via MSW; time via fake timers; never mock the module under test or your own DB layer in integration tests.
6. **Playwright**: use web-first assertions (`await expect(locator).toBeVisible()`), no fixed sleeps; auth via `storageState` setup project; run in CI with traces on first retry only (`trace: "on-first-retry"`).
7. **Flaky tests**: reproduce with repeats (`--repeat-each`), find nondeterminism (time, order, shared state, network, animations, unawaited promises), fix the cause. Quarantine only with a ticket and owner — never silently skip.
8. **Coverage**: use as a map of untested code, not a target; require tests for new branches.

## Don't
- No snapshot tests of large DOM trees as primary assertions; no `sleep`; no tests that pass when the feature is deleted.

## Verification checklist
- [ ] Each AC has a test at the right level
- [ ] New test fails without the change
- [ ] No arbitrary waits; deterministic data/time
- [ ] Suite runs green twice in a row

## Common failure modes
- Over-mocking → green tests, broken prod; e2e suite as the only safety net (slow, flaky).

Last verified: 2026-11-29 — Sources: vitest.dev (npm vitest 5.1.2 — check migration notes from v4 if upgrading); playwright.dev/docs/best-practices (npm @playwright/test 1.65.1); testing-library.com guiding principles; mswjs.io; nextjs.org/docs/app/guides/testing.
