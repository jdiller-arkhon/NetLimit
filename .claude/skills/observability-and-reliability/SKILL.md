---
name: observability-and-reliability
description: Instrument and operate services — structured logging, OpenTelemetry tracing and metrics, error tracking, SLIs/SLOs with error budgets, actionable alerting, health checks, timeouts, and graceful degradation. Use when adding logging, setting up monitoring/alerts, defining SLOs, investigating production incidents, adding instrumentation.ts in Next.js, or making a feature resilient to dependency failures.
---

# Observability and Reliability

## Purpose
Know what production is doing, find out before users complain, and degrade gracefully instead of failing hard.

## Procedure
1. **Structured logs**: JSON, one event per line, fields: `level, msg, timestamp, service, env, trace_id, span_id, request_id, user_id(hashed/opaque)`. Use a fast logger (e.g. pino). Never log secrets/PII payloads.
2. **Tracing**: OpenTelemetry. In Next.js, register in `instrumentation.ts` (`@vercel/otel` or OTel SDK). Propagate W3C `traceparent` across HTTP and queues. Add spans around DB calls, external APIs, and key business operations with attributes.
3. **Metrics**: RED for services (Rate, Errors, Duration histograms), USE for resources; business metrics (signups, bookings).
4. **Error tracking** (Sentry or similar) with source maps, release tags, and user-impact grouping; `error.tsx`/`global-error.tsx` report errors.
5. **SLIs/SLOs**: define per user journey (e.g. "99.5% of booking submissions succeed in < 2s over 28 days"). Error budget drives priorities.
6. **Alerting**: page on **symptoms** (SLO burn rate, multi-window), not causes (CPU 80%). Every alert links a runbook and is actionable; delete noisy alerts.
7. **Resilience**: timeouts on every network call; retries with jitter only for idempotent ops; circuit breaker / fallback (cached or reduced UI) for non-critical dependencies; bulkheads; load shedding.
8. **Health**: `/healthz` (liveness, no deps) vs `/readyz` (checks critical deps).

## Don't
- Don't `console.log` unstructured strings in production paths. Don't alert on everything. Don't retry non-idempotent calls.

## Verification checklist
- [ ] Logs structured with trace correlation
- [ ] Traces visible end to end for a test request
- [ ] SLOs defined for critical journeys; burn-rate alerts with runbooks
- [ ] Every outbound call has a timeout

## Common failure modes
- High-cardinality labels exploding metric cost; alert fatigue; retry storms amplifying outages.

Last verified: 2026-11-29 — Sources: opentelemetry.io/docs (JS SDK; @opentelemetry/api 1.10.0 on npm); nextjs.org/docs (instrumentation.ts, OpenTelemetry guide); Google SRE Workbook ch. 5 "Alerting on SLOs" (sre.google/workbook).
