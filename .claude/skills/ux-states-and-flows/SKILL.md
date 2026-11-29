---
name: ux-states-and-flows
description: Design and implement every UI state — loading (skeletons, Suspense, pending), empty, error, partial, success, offline, permission-denied, and edge cases — plus forms with validation and clear feedback, optimistic updates, and recoverable flows. Use when building any data-driven screen, form, async action, multi-step flow, or when reviewing UI for missing states; triggers include "form", "validation", "loading", "empty state", "error handling", "toast".
---

# UX States and Flows

## Purpose
The happy path is maybe 20% of the UX. The rest is states nobody designed.

## Procedure
1. **Enumerate states** for each view using [states-matrix.md](states-matrix.md): initial, loading, empty (first-use vs no-results vs cleared), success, partial, error (recoverable vs fatal), offline, unauthorized/forbidden, stale.
2. **Loading**: stream with `<Suspense>` + skeletons matching final layout (no layout shift); `loading.tsx` for route segments; delay spinners ~200ms to avoid flashes; button pending via `useFormStatus`/`useActionState` `pending`.
3. **Empty**: explain why it's empty and give the next action.
4. **Errors**: say what happened, why if known, and how to fix; keep user input; offer retry; `error.tsx` boundaries per segment; log with correlation ID shown to the user for support.
5. **Forms**: server validation is authoritative (zod in the Server Action), client validation for speed (same schema); validate on blur/submit, not every keystroke; inline field errors + summary; disable double-submit; preserve values on error; progressive enhancement (forms work before JS via Server Actions).
6. **Optimistic UI** with `useOptimistic` for low-risk, high-frequency actions; reconcile and roll back with a message on failure.
7. **Feedback**: confirm success in context (inline) — toasts for non-blocking, announced via `aria-live`; destructive actions → confirm or undo.
8. **Flows**: multi-step forms persist progress, allow back, show step count; deep-linkable where sensible; handle refresh mid-flow.

## Don't
- No blank screens; no "Something went wrong" without recovery; no clearing a form on error; no spinners for > 1s without context.

## Verification checklist
- [ ] Each state in the matrix designed and implemented
- [ ] Error paths exercised (simulate failures: network offline, 500, validation)
- [ ] Double-submit prevented; input preserved on error
- [ ] Status messages announced to assistive tech

## Common failure modes
- Empty and loading look identical; optimistic update never rolled back; errors only in console.

Last verified: 2026-11-29 — Sources: react.dev/reference (useActionState, useOptimistic, useFormStatus, Suspense); nextjs.org/docs (loading.tsx, error.tsx, forms with Server Actions); Nielsen Norman Group usability heuristics (nngroup.com).
