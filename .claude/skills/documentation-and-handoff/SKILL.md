---
name: documentation-and-handoff
description: Write documentation people use — README with quick start, setup and env var docs, architecture overview, runbooks, ADR links, code comments that explain why (not what), and session handoff notes summarizing state, decisions, and next steps. Use when creating a project, finishing a feature, changing setup/config/env vars, handing off work, ending a long session, or when asked to "document", "write a README", or "summarize where we are".
---

# Documentation and Handoff

## Purpose
A new contributor (or a fresh Claude session) can get running and make a correct change without asking anyone.

## Procedure
1. **README** ([readme-template.md](readme-template.md)): what it is (1 paragraph), quick start (copy-paste commands that work from a clean clone), scripts, env vars table (name, required, example, purpose), project structure, links to architecture/ADRs, deploy notes. Test the quick start yourself.
2. **`.env.example`** kept in sync with the env schema; never real secrets.
3. **Architecture note** (`docs/architecture.md`): context diagram (Mermaid), modules and responsibilities, data flow of key journeys, external dependencies, where decisions live (ADRs).
4. **Code comments explain why**: intent, invariants, non-obvious constraints, links to issues/specs, workaround reasons with removal conditions. Don't narrate what the code does. TSDoc on exported APIs.
5. **Runbooks** for operational tasks: symptom → diagnosis → fix → verify.
6. **Handoff note** at the end of significant work: what changed, current state (what works / verified), decisions made and why, open questions, known issues, exact next steps. Put it in the PR description or `docs/handoff/`.
7. Update docs **in the same PR** as the change they describe.

## Don't
- No stale docs (worse than none); no secret values; no auto-generated walls of text nobody reads; no "TODO: document".

## Verification checklist
- [ ] Quick start run from clean clone succeeds
- [ ] Env vars documented and `.env.example` matches schema
- [ ] Comments add why, not what
- [ ] Handoff lists state, decisions, next steps

## Common failure modes
- README describing a setup that no longer works; knowledge only in chat history.

Last verified: 2026-11-29 — Sources: Diátaxis documentation framework (diataxis.fr); github.com/mermaid-js/mermaid; tsdoc.org. Method skill.
