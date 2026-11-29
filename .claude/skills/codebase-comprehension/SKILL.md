---
name: codebase-comprehension
description: Explore an unfamiliar codebase before editing — map structure, find conventions, trace the relevant flow, and follow existing patterns with minimal focused diffs. Use at the start of work in any repo, before adding a feature or fixing a bug in code you haven't read this session, and when asked "how does X work", "where is Y", or "add Z like the existing ones".
---

# Codebase Comprehension

## Purpose
Code that ignores local conventions is wrong even when it works. Read first; write like the codebase already does.

## Procedure
1. **Orient (5 min)**: README, CLAUDE.md, `package.json` (scripts, deps, versions), framework configs (`next.config.*`, `tsconfig.json`, `eslint.config.*`/`biome.json`, Tailwind CSS entry), CI workflows, `git log --oneline -20`.
2. **Map**: directory tree 2–3 levels deep; identify entry points (routes in `app/`, server actions, API handlers, jobs), data layer, shared UI.
3. **Trace the relevant flow** end to end for your task: UI → action/route → service → DB. Read, don't skim, the files you'll change and their direct callers/callees.
4. **Extract conventions**: naming, file layout, error handling, validation library, data fetching pattern, test style and location, import aliases. Find the closest existing analogue to what you're building and mirror it.
5. **Plan the minimal diff**: change only what the task needs. Separate any refactor into its own step/commit.
6. For large repos, delegate broad searches to an Explore subagent and keep only conclusions in context.

Checklist of what to capture: [orientation-notes.md](orientation-notes.md).

## Do
- Use `rg`/Grep for symbol usages before changing any export.
- Note inconsistencies; follow the *newer/majority* pattern and mention it.

## Don't
- Don't introduce a new library/pattern where one already exists (second date lib, second fetch wrapper).
- Don't reformat untouched code; don't rename for taste.
- Don't edit files you haven't read.

## Verification checklist
- [ ] Read configs and the closest analogous feature
- [ ] Traced the flow you're changing
- [ ] Diff touches only task-relevant lines
- [ ] New code indistinguishable in style from neighbors

## Common failure modes
- Assuming the stack from memory (e.g. Pages Router patterns in an App Router repo).
- Missing a central utility and duplicating it.

Last verified: 2026-11-29 — method skill. Sources: code.claude.com/docs best practices ("explore first").
