---
name: system-design-fundamentals
description: Structured system design — functional and non-functional requirements, capacity estimates, boundaries, data flow, failure modes, and explicit tradeoff analysis. Use when designing a new system, service, or major feature; when asked "how would you architect", "design a system for", "will this scale", or before choosing infrastructure, storage, or integration patterns.
---

# System Design Fundamentals

## Purpose
Produce designs grounded in numbers and failure analysis, not fashion.

## Procedure
1. **Functional requirements**: core use cases, actors, critical paths. Rank them.
2. **Non-functional requirements** with numbers: users, RPS (peak/avg), data size & growth, latency targets (p95/p99), availability target, consistency needs, compliance (GDPR, PCI), budget, team size.
3. **Back-of-envelope**: storage/year, read:write ratio, bandwidth. Identify which resource binds first. ([estimates.md](estimates.md))
4. **Boundaries**: draw components and trust boundaries; identify sources of truth for each entity.
5. **Data flow**: trace the top 3 paths (read, write, async) through components. Mark sync vs async.
6. **Failure modes**: for each dependency — what if it's slow, down, returns garbage, or duplicates? Choose timeouts, retries (with jitter, idempotent only), fallbacks, circuit breaking.
7. **Tradeoffs**: for each major choice, state what's optimized and what's sacrificed (consistency vs availability, latency vs cost, simplicity vs flexibility).
8. Start with the **simplest architecture that meets the numbers** (often: one Next.js app + Postgres + a queue). Write an ADR for significant choices.

## Do
- Design for 10x current load, not 1000x. Note what changes at 100x.
- Make the source of truth for every piece of data explicit.

## Don't
- Don't add Kafka/microservices/Kubernetes without a requirement that demands them.
- Don't hand-wave "we'll cache it" without an invalidation strategy.

## Verification checklist
- [ ] NFRs quantified
- [ ] Estimates done; binding constraint identified
- [ ] Failure handling per dependency
- [ ] Tradeoffs stated; ADR written for big ones

## Common failure modes
- Designing for imaginary scale; ignoring operational cost and team capacity.
- Distributed transactions by accident (dual writes without outbox).

Last verified: 2026-11-29 — Sources: AWS Well-Architected Framework (docs.aws.amazon.com/wellarchitected); Google SRE Book (sre.google/books). Method-level; no versioned APIs.
