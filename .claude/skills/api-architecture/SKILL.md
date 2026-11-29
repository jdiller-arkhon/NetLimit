---
name: api-architecture
description: Choose and design APIs — Server Actions vs REST vs tRPC vs GraphQL, contracts and schemas, OpenAPI, versioning, error models (RFC 9457), idempotency keys, pagination, and rate limiting. Use when creating endpoints, exposing data to mobile/third parties, designing request/response shapes, handling retries, or when asked "REST or GraphQL", "how should the API look".
---

# API Architecture

## Purpose
APIs are long-lived contracts. Choose the style by consumer, make the contract explicit, and design for retries and evolution.

## Procedure
1. **Pick style by consumer** ([selection.md](selection.md)): own Next.js UI only → Server Actions + server components; TS monorepo clients → tRPC (or typed route handlers); public/third-party/mobile → REST + OpenAPI; many clients with divergent data needs over a graph → GraphQL.
2. **Schema first**: define request/response with zod (or OpenAPI) and derive types; validate at the boundary in and (for critical APIs) out.
3. **Resource design (REST)**: nouns, plural; standard methods; 201 + Location on create; 204 on delete; correct status codes.
4. **Error model**: RFC 9457 Problem Details (`application/problem+json`: type, title, status, detail, instance + `errors` extension for field errors). Never leak stack traces.
5. **Idempotency**: PUT/DELETE idempotent by design; for POST that creates/charges, accept `Idempotency-Key` header, store key→response for 24h+.
6. **Pagination**: cursor-based (opaque cursor, `limit` with max) for feeds/large tables; offset only for small admin lists.
7. **Versioning**: additive changes don't need a version. Breaking → new version (`/v2` or header), deprecation via `Deprecation`/`Sunset` headers and timeline.
8. **Protect**: authn on every non-public endpoint, per-resource authz, rate limits (429 + `Retry-After`), request size limits, CORS allowlist.
9. **Document**: OpenAPI 3.1 for public APIs; generate clients rather than hand-write.

## Don't
- Don't return 200 with `{error}` bodies. Don't expose DB IDs/columns 1:1 without thinking.
- Don't break consumers by renaming fields; add new and deprecate.

## Verification checklist
- [ ] Style justified by consumer
- [ ] Schemas validated at boundary
- [ ] Errors follow one model
- [ ] Mutating POSTs idempotent where retries possible
- [ ] Lists paginated with max limit
- [ ] Contract tests or schema snapshot in CI

## Common failure modes
- Unbounded list endpoints; chatty N+1 APIs; no idempotency on payment endpoints → double charges.

Last verified: 2026-11-29 — Sources: RFC 9457 (rfc-editor.org/rfc/rfc9457); OpenAPI 3.1 spec (spec.openapis.org); IETF draft-ietf-httpapi-idempotency-key-header (status: Internet-Draft, not RFC — unverified whether finalized); RFC 9745 Deprecation header; nextjs.org/docs (Server Actions, route handlers).
