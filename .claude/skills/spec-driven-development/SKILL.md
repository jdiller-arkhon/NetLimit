---
name: spec-driven-development
description: Convert a request into a short spec with testable acceptance criteria, scope, non-goals, and edge cases before coding. Use when a request is a feature, user story, or vague ask ("add a booking page", "let users…", "support X"), when scope is unclear, or before any work estimated at more than an hour.
---

# Spec-Driven Development

## Purpose
Acceptance criteria are the contract between intent and implementation, and the source of your tests.

## Procedure
1. Extract the **user goal** and the **actor(s)**.
2. Write **acceptance criteria** in Given/When/Then or checklist form — each must be observable and testable. Include error and edge behaviors, not just the happy path.
3. List **non-goals** explicitly (what you will NOT build now).
4. List **open questions**; resolve from code/docs or ask the user once, with recommended defaults.
5. Note **constraints**: data model impact, permissions, performance, accessibility (WCAG 2.2 AA), analytics, i18n.
6. Keep it to one screen. Save as `docs/specs/<feature>.md` if the repo has a docs folder or the feature is significant; otherwise keep it in the conversation/plan.
7. Map each AC to at least one test (unit, integration, or e2e) in the plan.

Template: [spec-template.md](spec-template.md).

## Do
- Write ACs from the user's perspective, not implementation steps.
- Include states: empty, loading, error, unauthorized, success.

## Don't
- Don't write a 10-page PRD for a small change.
- Don't let "obvious" requirements stay unwritten — they're the ones that get missed.

## Verification checklist
- [ ] Each AC observable and testable
- [ ] Non-goals listed
- [ ] Edge/error behaviors covered
- [ ] Every AC mapped to a test

## Common failure modes
- ACs that restate the request ("user can book") without defining success.
- Scope creep entering via unstated "while we're at it".

Last verified: 2026-11-29 — method skill. Sources: Gherkin reference (cucumber.io/docs/gherkin/reference).
