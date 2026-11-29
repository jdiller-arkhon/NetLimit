---
name: adversarial-self-review
description: Review your own diff as a hostile senior reviewer before presenting it — hunt edge cases, regressions, security holes, race conditions, and unhandled states. Use after implementing and before reporting done, committing, or opening a PR; triggers include "review my changes", "is this ready", "double-check", "anything I missed".
---

# Adversarial Self-Review

## Purpose
Authors are blind to their own assumptions. Switch roles deliberately: your goal is now to *break* the change.

## Procedure
1. Get the real diff: `git diff` (and `git diff --staged`). Review the diff, not your memory of it.
2. Read every hunk once for **intent** (does it do what the spec says?), then again with the attack lists in [attack-checklist.md](attack-checklist.md).
3. For each changed function, enumerate inputs: empty, null/undefined, huge, unicode, negative, duplicate, concurrent, unauthorized, slow network, partial failure.
4. Trace **callers** of anything whose signature or behavior changed (`grep` for usages). Regressions live there.
5. Check **what's missing**: tests for the new branches, error states in UI, migrations, docs, env vars, feature flags.
6. Fix real findings; for each one you consciously accept, write why.
7. For high-stakes changes (auth, payments, data migrations), additionally get an independent review from a subagent given only the diff and spec — not your conclusions.

## Do
- Rank findings by severity: data loss/security > incorrect behavior > perf > style.
- Write a failing test for each real bug you find before fixing it.

## Don't
- Don't review for style while missing logic bugs.
- Don't argue yourself out of a finding because fixing it is inconvenient.
- Don't present the change with known unhandled states unmentioned.

## Verification checklist
- [ ] Reviewed actual diff, every hunk
- [ ] Attack checklist applied
- [ ] Callers of changed APIs checked
- [ ] Each finding fixed (with test) or explicitly accepted with reason

## Common failure modes
- Reviewing only the happy path you just tested.
- Missing deleted code's responsibilities (what did the removed lines guarantee?).
- Trusting types as proof of runtime safety at boundaries.

Last verified: 2026-11-29 — Sources: OWASP Top 10:2025 (owasp.org/Top10/2025); Google Engineering Practices code review guide (google.github.io/eng-practices).
