# Debugging techniques
- **git bisect**: `git bisect start; git bisect bad; git bisect good <sha>; git bisect run pnpm vitest run path/to.test.ts`
- **Node inspector**: `node --inspect-brk`, or `NODE_OPTIONS=--inspect next dev`
- **Next.js**: server errors appear in the terminal, not browser console; check both. Distinguish build-time vs request-time. Next 16 dev logs split Compile vs Render time. Next.js DevTools MCP can expose logs/errors to agents.
- **Hydration mismatch**: look for `Date.now()`, `Math.random()`, locale formatting, `typeof window` branches in render.
- **Cache staleness**: confirm which cache (browser, CDN, `"use cache"`, fetch, React `cache()`), then confirm the invalidation path (`updateTag`/`revalidateTag`).
- **Flaky tests**: run 50x (`vitest run --repeat` / Playwright `--repeat-each=50`), look for time, order, shared state, network, animation.
- **Postgres**: `EXPLAIN (ANALYZE, BUFFERS)`, `pg_stat_statements`, lock waits in `pg_locks`.
- **Minimal repro**: new file, inline data, delete until bug disappears; last deletion is the clue.
