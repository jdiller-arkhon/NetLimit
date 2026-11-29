---
name: event-driven-and-async-systems
description: Design background jobs, queues, webhooks (sending and receiving), the transactional outbox, retries with backoff, idempotent consumers, and eventual consistency. Use when work shouldn't block a request (emails, image processing, AI calls), integrating webhooks (Stripe, GitHub), syncing systems, scheduling jobs, or when "dual write", "retry", "exactly once", or "queue" comes up.
---

# Event-Driven and Async Systems

## Purpose
Move slow or unreliable work off the request path without losing, duplicating, or reordering effects incorrectly.

## Procedure
1. **Decide async**: anything > ~1s, calling flaky third parties, or fan-out → enqueue. Respond fast with a status the UI can poll/subscribe to.
2. **Pick infrastructure by need**: Postgres-backed queue (e.g. pg-boss, Graphile Worker) when you already have Postgres and moderate volume; managed (SQS, Cloud Tasks, Inngest/Trigger.dev-style durable workflows, QStash) for serverless; Kafka only for high-throughput streaming/replay. Verify current versions before adopting.
3. **Never dual-write** (DB + queue separately). Use the **transactional outbox**: write the event row in the same DB transaction, a relay publishes it. ([patterns.md](patterns.md))
4. **Delivery is at-least-once** — make every consumer **idempotent** (dedupe table keyed by event/message ID, or natural idempotency via upserts).
5. **Retries**: exponential backoff + jitter, max attempts, then **dead-letter** with alerting. Only retry transient errors.
6. **Receiving webhooks**: verify signature on the *raw* body, check timestamp tolerance (replay), persist then ack quickly (2xx), process async, dedupe by event ID.
7. **Sending webhooks**: sign (HMAC-SHA256 with timestamp), retry with backoff, let receivers rotate secrets, document event schema with versions.
8. **Ordering**: don't assume it. Use per-entity sequence numbers/versions and ignore stale events.
9. **Observability**: propagate trace context through messages; metric queue depth, age of oldest message, failure rate.

## Don't
- Don't do long work inside a serverless request after responding unless the platform guarantees it (`after()` in Next.js is for short, non-critical work).
- Don't parse JSON before verifying webhook signatures.

## Verification checklist
- [ ] No dual writes; outbox or equivalent
- [ ] Consumers idempotent (tested by delivering twice)
- [ ] Backoff + DLQ + alert configured
- [ ] Webhooks: signature + replay protection tested

## Common failure modes
- Double emails/charges from retries; poison messages blocking a queue; silent DLQ growth.

Last verified: 2026-11-29 — Sources: microservices.io/patterns/data/transactional-outbox.html; Stripe webhook docs (docs.stripe.com/webhooks); Standard Webhooks spec (standardwebhooks.com); nextjs.org/docs `after()` API. Queue library versions not verified — run `npm view` before choosing.
