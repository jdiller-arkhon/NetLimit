---
name: task-decomposition-and-subagents
description: Decide how to split work, when to delegate to subagents, how to parallelize independent tasks, and how to keep the main context clean. Use for large tasks, broad codebase searches, multi-area changes, independent research questions, reviews needing an unbiased read, or when the context window is filling with file dumps.
---

# Task Decomposition and Subagents

## Purpose
Use parallelism and context isolation where they pay; avoid them where handoff costs exceed gains.

## Procedure
1. **Decompose** the goal into units with clear inputs/outputs. Mark dependencies; independent units are parallelizable.
2. **Delegate when**: (a) a broad search/read would flood your context and you only need the conclusion; (b) several independent tasks can run concurrently; (c) you want an *unanchored* review — give the reviewer the code/spec, not your conclusion.
3. **Do it yourself when**: it's a handful of tool calls, the target is known, or the steps are tightly coupled and need shared judgment.
4. **Brief like a peer**: goal, scope boundaries, what's already ruled out, files to start from, exact output format wanted, and what "done" means. The brief is all the context they get.
5. **Launch independent subagents in one batch** so they run concurrently. Don't duplicate delegated work yourself.
6. **Verify returns**: subagent findings arrive confident whether right or wrong. Spot-check key claims (open the cited file/line) before acting.
7. For code-writing in parallel, isolate (separate files or git worktrees) to avoid conflicting edits.

Brief template: [brief-template.md](brief-template.md).

## Don't
- Don't spawn agents for trivial lookups. Don't hand a reviewer your hypothesis — it'll come back "confirmed."
- Don't let two agents edit the same file concurrently.

## Verification checklist
- [ ] Each delegated task independent and well-scoped
- [ ] Briefs include goal, scope, start points, output format
- [ ] Parallel tasks launched together
- [ ] Key returned claims spot-checked

## Common failure modes
- Vague briefs → vague results. Over-delegation burning tokens on what three greps would answer.

Last verified: 2026-11-29 — Sources: code.claude.com/docs (subagents, skills `context: fork`, worktrees).
