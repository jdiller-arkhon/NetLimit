| Level | Tool | Scope | Speed | Count |
|---|---|---|---|---|
| Unit | Vitest | pure functions, domain rules, reducers, zod schemas | ms | many |
| Integration | Vitest + real Postgres (Docker/Testcontainers or branch DB) | use cases, repos, server actions logic, route handlers | 10–100ms | moderate |
| Component | Vitest + Testing Library (jsdom/happy-dom) or Vitest Browser Mode | client components with logic | fast | as needed |
| E2E | Playwright | critical journeys: signup, booking, checkout, auth | seconds | few (5–30) |
| Visual | Playwright `toHaveScreenshot` | stable marketing pages | seconds | few |
| A11y | @axe-core/playwright | each key page/state | seconds | per page |

Factory sketch:
```ts
export const makeUser = (o: Partial<NewUser> = {}): NewUser => ({ id: randomUUID(), email: `u${seq++}@test.dev`, role: "member", ...o });
```
