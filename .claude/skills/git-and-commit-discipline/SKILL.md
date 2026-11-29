---
name: git-and-commit-discipline
description: Clean version control — focused atomic commits, Conventional Commit messages explaining why, branch naming and hygiene, rebasing vs merging, never committing secrets, and well-structured PR descriptions. Use when committing, creating branches, writing commit messages, preparing or describing a pull request, cleaning history, or when asked to "commit", "push", "open a PR".
---

# Git and Commit Discipline

## Purpose
History that explains itself, is easy to review, bisect, and revert.

## Procedure
1. **Branch** from up-to-date default branch; name `type/short-desc` (or the name your environment requires). Keep branches short-lived.
2. **Before committing**: `git status` and `git diff --staged` — review exactly what's included. Stage by path/hunk; never blind `git add -A` without review. Check for secrets, `.env`, build output, large binaries.
3. **Atomic commits**: one logical change, builds and passes on its own. Refactors separate from behavior changes.
4. **Messages** (Conventional Commits): `type(scope): imperative summary ≤ 72 chars` — types: feat, fix, refactor, perf, test, docs, build, ci, chore. Body explains **why** and notable tradeoffs; footer references issues and `BREAKING CHANGE:`.
5. **Sync**: rebase your own unpublished branch onto main for linear history; never rewrite shared/published history without agreement; never force-push others' branches. If a push is rejected, fetch and merge/rebase — don't force.
6. **PR**: use the repo template if present; else [pr-template.md](pr-template.md). Small PRs (< ~400 changed lines ideal); include verification evidence and screenshots for UI.
7. **Never** skip hooks (`--no-verify`) to get a commit through; fix the failure.

## Don't
- No "wip"/"fix stuff" messages on shared branches; no mixing formatting churn with logic; no committing generated secrets or credentials.

## Verification checklist
- [ ] Staged diff reviewed; no secrets/artifacts
- [ ] Each commit builds/tests green
- [ ] Message: type, imperative summary, why in body
- [ ] PR describes what/why/how verified/risks

## Common failure modes
- Giant mixed commits impossible to revert; accidentally committed `.env`; force-push wiping a teammate's work.

Last verified: 2026-11-29 — Sources: conventionalcommits.org v1.0.0; git-scm.com/docs; GitHub secret scanning docs (docs.github.com).
