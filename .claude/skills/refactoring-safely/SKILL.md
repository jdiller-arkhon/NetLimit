---
name: refactoring-safely
description: Change code structure without changing behavior — characterization tests first, small reversible steps, automated refactorings, parallel change (expand/contract) for APIs, strangler fig for big rewrites, and verification at every step. Use when asked to refactor, clean up, restructure, rename, extract, migrate patterns, upgrade frameworks, or reduce tech debt, and before modifying legacy or untested code.
---

# Refactoring Safely

## Purpose
Improve design while keeping the system working at every commit.

## Procedure
1. **Separate refactors from behavior changes** — different commits (ideally different PRs).
2. **Safety net**: if the code lacks tests, write **characterization tests** that capture current behavior (including weird behavior) at the public boundary. Golden-master/snapshot of outputs is acceptable here.
3. **Small steps**: one mechanical transformation at a time (rename, extract function, inline, move, introduce parameter object). Run tests + typecheck after each. Commit when green.
4. **Use tools**: IDE/TS language-service renames, codemods (jscodeshift, ast-grep, official framework codemods like `npx @next/codemod`) over regex edits.
5. **Public APIs**: parallel change — add new, migrate callers, remove old. Mark deprecated with `/** @deprecated use X */`.
6. **Big rewrites**: strangler fig — route a slice to the new implementation behind a flag, expand, retire old. Never a big-bang rewrite branch.
7. **Stop condition**: when the code is good enough for the change you actually need to make. Refactor toward a goal.

## Don't
- No refactor + feature in one diff; no refactor without a green test run before starting; no long-lived refactor branches.

## Verification checklist
- [ ] Tests green before first step and after each step
- [ ] Behavior identical (characterization tests unchanged)
- [ ] Each commit builds and passes
- [ ] No behavioral changes hidden in "cleanup"

## Common failure modes
- "While I'm here" behavior changes; codemod edge cases unreviewed; deleting code whose side effects were relied upon.

Last verified: 2026-11-29 — Sources: Martin Fowler, *Refactoring* 2nd ed. & refactoring.com catalog; Michael Feathers, *Working Effectively with Legacy Code* (characterization tests); martinfowler.com/bliki/StranglerFigApplication.html & ParallelChange.html; nextjs.org/docs codemods.
