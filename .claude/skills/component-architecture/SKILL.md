---
name: component-architecture
description: Design React components — composition over configuration, props API design, compound components, slots via children, state placement and lifting, controlled vs uncontrolled, server/client split, refs (ref as prop in React 19), and avoiding prop drilling and unnecessary effects. Use when creating or refactoring components, designing a component's props, deciding where state lives, or when components have boolean-prop explosion or excessive useEffect.
---

# Component Architecture

## Purpose
Components that are easy to use correctly, hard to misuse, and cheap to change.

## Procedure
1. **Responsibility**: one reason to change. Split presentational vs data-owning; in App Router, data-owning is usually a Server Component wrapping client leaves.
2. **Props API**: small, typed, named after domain/intent. Prefer `variant: "primary" | "ghost"` over `isPrimary, isGhost` booleans. Spread native props (`ComponentProps<"button">`) for primitives; forward `className` merged with `cn()`.
3. **Composition**: use `children` and slot props before adding config; compound components (`<Tabs><Tabs.List/>…`) for related parts sharing context.
4. **State placement**: keep state as low as possible; lift only to the nearest common owner; URL (`searchParams`) for shareable state (filters, tabs, pagination); server for persisted state; context for low-frequency global values (theme, session) — not for fast-changing state.
5. **Derive, don't sync**: compute from props/state during render; don't mirror props into state; avoid `useEffect` for data transformation or event-driven logic (see "You Might Not Need an Effect").
6. **Controlled vs uncontrolled**: support both for inputs (`value`/`onChange` + `defaultValue`); forms with Server Actions can stay uncontrolled.
7. **Refs**: React 19 passes `ref` as a regular prop — `forwardRef` no longer needed for new code.
8. **Performance**: if the React Compiler is enabled (Next 16 `reactCompiler: true`), don't hand-add `useMemo`/`useCallback`; otherwise memoize only measured hot spots.
9. Patterns: [patterns.md](patterns.md).

## Don't
- No boolean-prop explosion; no components > ~200 lines without reason; no effects to fetch data a Server Component could load; no index as key for reorderable lists.

## Verification checklist
- [ ] Props typed, minimal, intent-named
- [ ] No derived state stored; no unnecessary effects
- [ ] State at the lowest correct level (URL for shareable)
- [ ] `"use client"` only where needed

## Common failure modes
- Context re-render storms; god components; leaky abstractions requiring callers to know internals.

Last verified: 2026-11-29 — Sources: react.dev/learn (Thinking in React, You Might Not Need an Effect); react.dev/blog/2024/12/05/react-19 (ref as prop); nextjs.org/blog/next-16 (React Compiler stable, opt-in); npm registry react 19.3.1.
