| Consumer | Recommended | Why |
|---|---|---|
| Own Next.js UI | Server Actions / RSC | no API layer to maintain, progressive enhancement |
| TS clients in same monorepo | tRPC or typed handlers | end-to-end types |
| Mobile / partners / public | REST + OpenAPI 3.1 | universal, cacheable, tooling |
| Many clients, graph-shaped data, field selection | GraphQL (+ persisted queries, depth/cost limits) | flexible reads; costs: caching, N+1, complexity |
| Server-to-server events | Webhooks (signed) | see event-driven skill |

Problem Details example:
```json
{ "type": "https://example.com/errors/validation", "title": "Invalid request", "status": 422,
  "detail": "2 fields failed validation", "errors": { "email": ["Invalid email"] } }
```
