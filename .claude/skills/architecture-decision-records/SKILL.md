---
name: architecture-decision-records
description: Write lightweight ADRs capturing context, options, decision, tradeoffs, and consequences for significant technical choices. Use when choosing a framework, database, ORM, auth provider, hosting, API style, state management, or any decision that's costly to reverse; triggers include "should we use X or Y", "decide", "why did we", "document this decision".
---

# Architecture Decision Records

## Purpose
Future maintainers (including future you) need the *why*, the alternatives, and the conditions under which to revisit.

## Procedure
1. **Is it ADR-worthy?** Yes if it's hard to reverse, affects multiple modules, constrains future choices, or was contested. No for local implementation details.
2. Location: `docs/adr/NNNN-kebab-title.md` (create the folder if absent; follow existing numbering if present).
3. Fill the template in [adr-template.md](adr-template.md): Context (forces, constraints), Options (≥2, with pros/cons), Decision, Consequences (positive, negative, follow-ups), Revisit-when triggers.
4. Status lifecycle: Proposed → Accepted → (Superseded by NNNN | Deprecated). Never edit an accepted ADR's decision — supersede it.
5. Link the ADR from the PR and from relevant code (short comment at the seam).
6. Keep it to ~1 page.

## Do
- Record rejected options and why — that's the most valuable part.
- Cite sources and versions evaluated with dates.

## Don't
- Don't write ADRs after the fact as justification theatre — write when deciding.
- Don't bury the decision; first line of Decision section states it plainly.

## Verification checklist
- [ ] ≥2 options with tradeoffs
- [ ] Consequences include negatives
- [ ] Revisit triggers stated
- [ ] Numbered, dated, status set, linked

## Common failure modes
- ADR sprawl for trivial choices; ADRs that never get superseded and silently go stale.

Last verified: 2026-11-29 — Sources: Michael Nygard, "Documenting Architecture Decisions" (cognitect.com, 2011); adr.github.io (MADR template).
