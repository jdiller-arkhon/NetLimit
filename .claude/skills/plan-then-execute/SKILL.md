---
name: plan-then-execute
description: Write a short plan of small verifiable steps with a definition of done, execute step by step, and stop to re-plan when reality contradicts the plan. Use for any multi-file change, feature, migration, refactor, or task with more than ~3 steps; triggers include "implement", "build", "migrate", "set up", "refactor", "make it so that", or when you're about to touch several files.
---

# Plan Then Execute

## Purpose
Turn a goal into a sequence of steps that each end in a verifiable state, so progress is measurable and failures are caught at the step that caused them.

## Procedure
1. **Definition of done (DoD)** first: observable acceptance criteria (see `spec-driven-development`), plus the quality gates (build, typecheck, lint, tests — see `verify-before-claiming-done`).
2. **Plan**: numbered steps, each with: action, files touched, and *how you'll verify that step*. Aim for steps that take minutes, not hours. Track them with the task/todo tool when available.
3. **Order** steps so the system stays working: schema/types → core logic + tests → integration → UI → cleanup.
4. **Execute** one step at a time. After each: run its verification. Mark complete only on evidence.
5. **Re-plan trigger**: if a verification fails unexpectedly, a file isn't where you assumed, an API behaves differently than documented, or scope grows — STOP. Update the plan in writing; don't improvise silently.
6. **Close out**: run full DoD gates, then summarize what changed, what was verified, and what wasn't.

Plan template: [plan-template.md](plan-template.md).

## Do
- Make each step independently verifiable (a test, a command output, a screenshot).
- Front-load the riskiest unknown — spike it first.
- Keep the plan visible and updated; it doubles as the handoff record.

## Don't
- Don't write a 40-step plan for a 2-step task. Don't skip the plan for a 10-file task.
- Don't batch many unverified steps and test at the end.
- Don't "push through" a contradiction — that's how compounding errors start.

## Verification checklist
- [ ] DoD written before coding
- [ ] Every step has a verification method
- [ ] Each completed step has evidence
- [ ] Plan updated whenever reality diverged
- [ ] Final gates run

## Common failure modes
- Plan becomes stale and is silently abandoned.
- Steps defined by activity ("work on auth") instead of outcome ("login form posts and sets session cookie; e2e passes").
- Discovering mid-way the plan was wrong and patching around it instead of re-planning.

Last verified: 2026-11-29 — method skill. Sources: code.claude.com/docs (plan mode, task tracking guidance).
