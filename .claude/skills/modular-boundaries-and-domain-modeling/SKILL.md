---
name: modular-boundaries-and-domain-modeling
description: Design a modular monolith with explicit module boundaries, domain models, ports and adapters, and correct dependency direction; decide when (not) to split into services. Use when structuring a new app's backend, when business logic is leaking into routes/components, when modules import each other's internals, or when someone proposes microservices.
---

# Modular Boundaries and Domain Modeling

## Purpose
Keep business rules isolated, testable, and independent of frameworks, so the system can evolve (or split) without rewrites.

## Procedure
1. **Identify bounded contexts** from the domain language (e.g. Catalog, Booking, Billing, Identity). One module per context.
2. **Module layout** (per module): `domain/` (entities, value objects, pure rules), `application/` (use cases orchestrating domain + ports), `infrastructure/` (DB repos, HTTP clients — adapters), `index.ts` (the public API). See [layout.md](layout.md).
3. **Dependency rule**: UI/routes → application → domain. Infrastructure implements ports defined by application/domain. Domain imports nothing framework-specific.
4. **Cross-module access only via the other module's public `index.ts`** or via events. No reaching into another module's tables or internals.
5. **Model invariants in the domain**: make illegal states unrepresentable (discriminated unions, branded IDs, value objects with validated constructors).
6. **Enforce boundaries** with tooling (ESLint `no-restricted-imports`/boundaries plugin, dependency-cruiser, or TS project references).
7. **Split into a service only when** a module needs independent scaling, deployment cadence, a different runtime, or team ownership — and its boundary has been stable. Write an ADR.

## Do
- Keep Next.js routes/actions thin: parse → call use case → map result.
- Test domain + application with in-memory adapters; fast and deterministic.

## Don't
- Don't build generic repositories wrapping an ORM for its own sake; ports should express domain needs.
- Don't share DB tables across modules.

## Verification checklist
- [ ] Domain code has no framework/ORM imports
- [ ] Cross-module imports only via public API (enforced by lint)
- [ ] Use cases unit-testable without DB/network

## Common failure modes
- "Distributed monolith": services that must deploy together.
- Anemic domain: all logic in route handlers and components.

Last verified: 2026-11-29 — Sources: Alistair Cockburn, "Hexagonal Architecture" (alistair.cockburn.us); Martin Fowler, "MonolithFirst" (martinfowler.com/bliki/MonolithFirst.html); dependency-cruiser docs (github.com/sverweij/dependency-cruiser).
