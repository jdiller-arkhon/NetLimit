| State | Trigger | UI | Copy | Action |
|---|---|---|---|---|
| Loading | initial fetch | skeleton | — | — |
| Empty (first use) | no data yet | illustration/text | "No bookings yet" | "Book your first session" |
| Empty (no results) | filter/search | text | "No results for 'x'" | clear filters |
| Error (recoverable) | 5xx/network | inline banner | what + how | Retry |
| Error (validation) | 4xx | field-level | specific fix | — |
| Forbidden | 403 | page | "You don't have access" | request access / sign in |
| Offline | navigator.onLine=false | banner | "You're offline" | queued/disabled actions |
| Success | mutation ok | inline confirm/toast | outcome | next step / undo |
| Partial | some widgets fail | per-widget error | — | per-widget retry |
