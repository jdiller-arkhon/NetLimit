---
name: root-cause-debugging
description: Systematic debugging — reproduce, isolate, form a falsifiable hypothesis, test it, fix the cause not the symptom, and add a regression test. Use for any bug, failing test, crash, flaky behavior, "it doesn't work", "why is X happening", unexpected output, performance regressions, or production errors.
---

# Root-Cause Debugging

## Purpose
Guess-and-patch fixes mask bugs and create new ones. Find *why*, then fix that.

## Procedure
1. **Capture the failure precisely**: exact error, stack trace, input, environment, expected vs actual. Read the whole error message — the answer is often in line 2.
2. **Reproduce reliably**, ideally as an automated failing test. No repro → gather more data (logs, traces) before changing code.
3. **Isolate**: shrink the input; bisect (`git bisect run <test>` for regressions); comment out halves; check boundaries (network, DB, serialization, server/client).
4. **Hypothesize**: write one falsifiable sentence ("the cache returns stale data because the tag isn't invalidated on update"). Predict what you'd observe if true.
5. **Test the hypothesis** with the cheapest experiment: a log line, a debugger breakpoint, a unit test. One variable at a time.
6. **Fix the cause** at the layer it originates. Ask "why" until you hit something you can change that prevents the class of bug.
7. **Regression test**: the step-2 test now passes; confirm it fails without the fix.
8. **Look for siblings**: grep for the same pattern elsewhere.
9. Remove temporary debug logging.

Technique reference: [techniques.md](techniques.md).

## Do
- Keep a short log of hypotheses tried and results — prevents loops.
- Distrust "impossible": verify the code that's running is the code you're reading (stale build, cache, wrong env, wrong branch).

## Don't
- Don't change multiple things at once.
- Don't add try/catch, retries, timeouts, or `?.` to make a symptom disappear.
- Don't mark flaky tests as skipped — find the nondeterminism.

## Verification checklist
- [ ] Reproduced before fixing
- [ ] Root cause stated in one sentence with evidence
- [ ] Regression test fails before, passes after
- [ ] Sibling occurrences checked

## Common failure modes
- Fixing where the error *surfaces* rather than where bad data *enters*.
- Three-attempt thrash: if three fixes failed, your model of the system is wrong — go back to step 3.

Last verified: 2026-11-29 — Sources: git-scm.com/docs/git-bisect; Node.js debugging guide (nodejs.org/en/learn/getting-started/debugging).
