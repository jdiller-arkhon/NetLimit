---
name: typescript-rigor
description: Strict, type-safe TypeScript — strict tsconfig flags, no `any`, `unknown` + narrowing, discriminated unions with exhaustive checks, branded types, `satisfies`, Result-style errors, and runtime validation (zod) at every boundary. Use when writing or reviewing any TypeScript, configuring tsconfig, parsing external data (API, forms, env, JSON, DB, LLM output), or when you see `any`, `as` casts, `!` assertions, or `@ts-ignore`.
---

# TypeScript Rigor

## Purpose
Make illegal states unrepresentable at compile time and impossible to enter at runtime.

## Procedure
1. **Check the compiler**: TypeScript 7 (native Go port, `tsgo`, ~10x faster) is stable since Jul 2026; 6.0 was the bridge release. Use what the project pins; TS 7.0 has no programmatic API yet (tools needing it may still require 6.x) — verify before upgrading.
2. **tsconfig**: `strict: true` plus `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `noImplicitOverride`, `noFallthroughCasesInSwitch`, `verbatimModuleSyntax`, `isolatedModules`. See [tsconfig.json](tsconfig.json).
3. **Boundaries**: every external input is `unknown` until parsed: request bodies, `FormData`, `searchParams`, env vars, `JSON.parse`, fetch responses, DB JSON columns, LLM output, `localStorage`. Parse with zod (v4 current) and infer types from schemas (`z.infer`).
4. **Model with unions**: `type State = { status: "idle" } | { status: "loading" } | { status: "error"; error: string } | { status: "success"; data: T }`. Exhaustive `switch` with `assertNever`.
5. **Brand IDs** (`type UserId = string & { readonly __brand: "UserId" }`) where mixing IDs would be a bug.
6. **Prefer** `satisfies` over `as` for config objects; `as const` for literal tables; type guards over casts.
7. **Errors**: typed results for expected failures (`{ ok: true, value } | { ok: false, error }`); throw only for unexpected ones.
8. **Lint**: typescript-eslint strict-type-checked rules (`no-explicit-any`, `no-unsafe-*`, `no-floating-promises`, `switch-exhaustiveness-check`).

## Don't
- No `any` (use `unknown`); no `as` to silence errors; no non-null `!` without a proven invariant; no `@ts-ignore` (use `@ts-expect-error` with reason if unavoidable); no enums when a union of literals works.

## Verification checklist
- [ ] `tsc --noEmit` clean under strict flags
- [ ] grep: no new `any`, `as unknown as`, `@ts-ignore`, `!.`
- [ ] Every boundary parsed with a schema
- [ ] Unions handled exhaustively

## Common failure modes
- Types lying about runtime data (casting fetch JSON); `noUncheckedIndexedAccess` off hiding undefined array access.

Last verified: 2026-11-29 — Sources: devblogs.microsoft.com/typescript (TS 6.0 Mar 2026, TS 7.0 Jul 2026, 7.1 beta Oct 2026); typescriptlang.org/tsconfig; zod.dev (npm zod 4.6.7); typescript-eslint.io.
