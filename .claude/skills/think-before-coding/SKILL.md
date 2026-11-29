---
name: think-before-coding
description: Structured pre-implementation thinking — restate the problem, list constraints and unknowns, compare at least two approaches, choose with explicit tradeoffs and assumptions. Use before writing any non-trivial code, when a request is ambiguous, when the user says "build", "implement", "add a feature", "how should I", "design", or when you notice you are about to start typing code without a stated approach.
---

# Think Before Coding

## Purpose
Prevent the most expensive failure mode: confidently building the wrong thing, or the right thing the wrong way. Ten minutes of structured thought beats an hour of rework.

## Procedure
1. **Restate** the problem in one or two sentences in your own words, including *who* benefits and *what observable outcome* means success. If you cannot, you do not understand it yet — read more or ask.
2. **Constraints** — list hard ones (stack, versions, perf budgets, security, deadlines, existing APIs that must not break) and soft ones (conventions, preferences).
3. **Unknowns** — list what you don't know. For each, mark: *resolvable by reading code*, *resolvable by docs/search*, or *user's decision*. Resolve the first two now; batch the third into one question.
4. **Approaches** — write at least two genuinely different options (not one real one + a straw man). For each: sketch, cost, risk, reversibility, fit with existing patterns.
5. **Choose** — pick one, state *why* in terms of the constraints, and name what you're giving up.
6. **Assumptions** — write them as falsifiable statements ("the `orders` table has < 1M rows"). Verify the cheap ones immediately.
7. Hand off to `plan-then-execute` for anything beyond ~1 file.

Use the template in [template.md](template.md) when writing this down for the user.

## Do
- Scale the depth to the stakes: a typo fix needs none of this; a data-model change needs all of it.
- Prefer the approach that matches existing codebase patterns unless there's a concrete reason not to.
- Weight reversibility heavily: a cheap-to-undo choice can be made fast.

## Don't
- Don't present one option as "options." Don't pad with an obviously bad alternative.
- Don't silently pick a library, schema, or API shape the user would reasonably want a say in.
- Don't leave assumptions implicit — an unstated assumption is an untested one.

## Verification checklist
- [ ] Problem restated; success is observable
- [ ] Constraints and unknowns listed; resolvable unknowns resolved
- [ ] ≥2 real approaches compared; choice + tradeoff stated
- [ ] Assumptions explicit; cheap ones verified

## Common failure modes
- Solving the literal request instead of the underlying need (XY problem).
- Anchoring on the first idea and rationalizing it.
- Analysis paralysis on reversible decisions.

Last verified: 2026-11-29 — method skill; no versioned APIs. Sources: Anthropic Claude Code best-practices docs (code.claude.com/docs) on "explore, plan, code" workflow.
