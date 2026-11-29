---
name: simplicity-and-scope-discipline
description: Guard against over-engineering, speculative abstraction, and silent scope expansion — solve the stated problem with the simplest design that meets real requirements, and flag (don't do) extra scope. Use when designing, when tempted to add a generic layer/config/plugin system, when you notice unrelated improvements, or when the user asks for "simple", "minimal", "MVP", or "just".
---

# Simplicity and Scope Discipline

## Purpose
Every line is a liability. The best code is the code that solves today's real problem and is easy to change tomorrow.

## Procedure
1. Re-read the request. Write the **smallest change that fully satisfies it** (including its quality bar — tests, a11y, errors).
2. For every abstraction you're about to add, require a **current** second use case. Rule of three: duplicate twice, abstract on the third.
3. Prefer, in order: delete code > reuse existing > platform/framework built-in > small local code > new dependency > new abstraction/service.
4. **Unrelated issues** you notice: list them under "Noticed, not changed" in your report (or suggest a follow-up task). Don't fix silently.
5. **Scope growth needed** to do the task right (e.g. a migration you didn't expect)? Stop and tell the user with the reason and cost.

## Do
- Make code easy to change, not pre-changed for imagined futures.
- Use plain functions and data before classes, factories, DI containers, or event buses.

## Don't
- No config options nobody asked for; no "just in case" interfaces with one implementation; no premature microservices, caches, or queues.
- No drive-by refactors in a feature diff.
- But: don't cut *required* quality (validation, error states, tests) in the name of simplicity.

## Verification checklist
- [ ] Every new abstraction has ≥2 current uses
- [ ] Diff contains nothing outside the request
- [ ] Extra findings reported, not silently applied
- [ ] No new dependency where platform/existing code suffices

## Common failure modes
- "Framework-itis": building a generic system for a single feature.
- Gold-plating that delays delivery and expands review surface.

Last verified: 2026-11-29 — method skill. Sources: Sandi Metz "The Wrong Abstraction" (sandimetz.com, 2016); Martin Fowler, "Yagni" (martinfowler.com/bliki/Yagni.html).
