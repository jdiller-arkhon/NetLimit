---
name: verify-before-claiming-done
description: Evidence-based completion — run build, typecheck, lint, and tests, actually exercise the feature, inspect real output, and never report success without proof. Use before saying "done", "fixed", "works", "complete", before committing or opening a PR, after any code change, and whenever you are about to summarize work for the user.
---

# Verify Before Claiming Done

## Purpose
"It should work" is not a status. Only observed evidence counts.

## Procedure
1. **Discover the project's gates**: read `package.json` scripts, CI config (`.github/workflows/*`), and README. Use the project's commands, not guesses.
2. **Run, in order**, stopping at first failure:
   - Typecheck: `tsc --noEmit` (or `pnpm typecheck`). Note: TypeScript 7 (native, `tsgo`) is current stable; use whatever the project pins.
   - Lint: `eslint .` / `biome check` (Next.js 16 removed `next lint`; `next build` no longer lints).
   - Unit/integration tests: `vitest run` (not watch mode).
   - Build: `next build` (catches server/client boundary and route errors tests miss).
3. **Exercise the feature for real**: start the app and hit the route / click the flow (Playwright or curl), run the CLI, call the endpoint. For UI, take a screenshot and look at it (`visual-qa-review`).
4. **Inspect output**, don't just check exit codes: read the test names that ran, confirm the new test is among them, check counts didn't drop, check logs for warnings/errors.
5. **Prove the test can fail**: for a bug fix, confirm the regression test fails without the fix (stash or revert temporarily).
6. **Report** with evidence: which commands ran, pass/fail counts, what you exercised manually, and what you could NOT verify and why.

Report template: [report-template.md](report-template.md).

## Do
- Quote real command output (trimmed) when reporting.
- Say "not verified" explicitly for anything you couldn't run (no DB, no credentials, Windows-only, etc.).
- Re-run the full suite after the last edit, not before it.

## Don't
- Don't claim "tests pass" if you only ran one file. Don't claim "builds" from a dev server that hot-reloaded.
- Don't skip, `.only`, or weaken assertions to get green.
- Don't treat "no errors in the editor" as a typecheck.

## Verification checklist
- [ ] Typecheck, lint, tests, build all run after final edit
- [ ] Feature exercised end to end; output inspected
- [ ] New/changed tests confirmed to run and to fail without the fix
- [ ] Report lists evidence and unverified items

## Common failure modes
- Running stale commands from memory that don't match the repo.
- Passing tests that never executed the changed code path.
- Hiding a skipped step inside a confident summary.

Last verified: 2026-11-29 — Sources: nextjs.org/blog/next-16 (next lint removed; build no longer lints), devblogs.microsoft.com/typescript (TS 7.0 stable, Jul 2026), npm registry (vitest 5.1.2, @playwright/test 1.65.1).
