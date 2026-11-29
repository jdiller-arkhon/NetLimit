# Attack checklist

## Correctness
- Off-by-one, inclusive/exclusive ranges, empty collections, single element
- Null/undefined, optional chaining hiding bugs, `0`/`""` falsy traps
- Time: timezones, DST, `Date` parsing, clock skew, ordering assumptions
- Money/precision: floats for currency (use integer minor units / decimal)
- Concurrency: double-submit, races between read and write, stale closures, unawaited promises
- Idempotency: retry of the same request/action/webhook

## State & UX
- Loading, empty, error, partial, offline, unauthorized states rendered?
- Optimistic update rollback on failure?
- Back button / refresh / deep link mid-flow

## Security (OWASP 2025 lens)
- Authorization checked server-side for *this resource* (IDOR)?
- Input validated at the boundary (zod) ; output encoded; no `dangerouslySetInnerHTML` with user data
- Secrets not logged, not sent to client, not in `NEXT_PUBLIC_*`
- SSRF on any user-supplied URL; open redirects
- New dependency? supply-chain check (see dependency-selection)
- Errors: fail closed, no stack traces to users (A10 Mishandling of Exceptional Conditions)

## Regressions
- All callers of changed exports still correct?
- Removed code: what invariant did it enforce?
- DB migration reversible / backward compatible with running code?
- Cache invalidation: does the write path invalidate every reader?

## Performance
- N+1 queries, unbounded lists, missing pagination/limits, missing index
- Client bundle growth (server-only code leaking into client components)
