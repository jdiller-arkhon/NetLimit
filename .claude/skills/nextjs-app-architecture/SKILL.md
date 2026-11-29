---
name: nextjs-app-architecture
description: Current Next.js (16.x) App Router architecture — server vs client components, Cache Components and "use cache", rendering/PPR, Server Actions, route handlers, proxy.ts (formerly middleware), async request APIs, and runtime choice. Use when building or reviewing any Next.js route, page, layout, data fetching, mutation, caching, or when you see "use client", "use server", "use cache", revalidate, middleware, or proxy.
---

# Next.js App Architecture (v16)

## Purpose
Use the App Router's current model correctly; avoid patterns removed or deprecated in Next.js 16.

## Procedure
1. **Check the installed version** (`node_modules/next/package.json`). This skill targets 16.x (registry latest 16.4.6 on 2026-11-29). If < 16, consult that version's docs.
2. **Default to Server Components.** Add `"use client"` only at the leaves that need state, effects, browser APIs, or event handlers. Pass server-fetched data down as props; pass Server Components to client components via `children`.
3. **Data fetching** in Server Components, close to where it's used. Dedupe with React `cache()`. Put DB access in a server-only module (`import "server-only"`).
4. **Caching (Cache Components)**: enable `cacheComponents: true` in `next.config.ts`. Caching is opt-in: mark cacheable functions/components with `"use cache"`, set lifetime with `cacheLife()`, label with `cacheTag()`. Everything else renders at request time. Wrap dynamic parts in `<Suspense>` so the static shell prerenders (PPR).
5. **Mutations**: Server Actions (`"use server"`) for app-internal form/mutation flows. Always validate input (zod) and **re-check authorization inside every action** — actions are public HTTP endpoints. After writes: `updateTag(tag)` for read-your-writes, `revalidateTag(tag, 'max')` for SWR, `refresh()` for uncached data.
6. **Route handlers** (`app/api/**/route.ts`) for webhooks, third-party/public APIs, non-React clients, streaming endpoints.
7. **Request APIs are async**: `await params`, `await searchParams`, `await cookies()`, `await headers()`, `await draftMode()`.
8. **proxy.ts** (replaces `middleware.ts`, runs on Node.js) for request interception: redirects, rewrites, coarse auth gating. Never as the *only* authz check — re-check at data access.
9. **Runtime**: Node.js by default. Edge only for a measured need and compatible deps.
10. Use `loading.tsx`, `error.tsx`, `not-found.tsx`, and `default.tsx` (required for parallel route slots in 16).

Patterns and code: [patterns.md](patterns.md). Removed/deprecated list: [deprecated.md](deprecated.md).

## Don't
- Don't fetch your own route handlers from Server Components — call the function directly.
- Don't import server modules into client components; don't put secrets in `NEXT_PUBLIC_*`.
- Don't use `useEffect` for initial data fetching that a Server Component can do.

## Verification checklist
- [ ] `"use client"` only at necessary leaves
- [ ] Every Server Action validates input and checks authz
- [ ] Cache tags invalidated on every write path
- [ ] No sync request APIs; no single-arg `revalidateTag`
- [ ] `next build` passes; route segment outputs inspected

## Common failure modes
- Whole trees turned client by a top-level `"use client"`.
- Stale UI after mutation (missing tag invalidation).
- Treating proxy/middleware auth as sufficient (CVE-2025-29927 showed middleware bypass risk).

Last verified: 2026-11-29 — Sources: nextjs.org/blog/next-16 (Cache Components, proxy.ts, updateTag/refresh, async APIs, removals); nextjs.org/docs (App Router); npm registry next@16.4.6. Not individually verified: changes introduced in 16.1–16.4 minors — check nextjs.org/blog before relying on newer APIs.
