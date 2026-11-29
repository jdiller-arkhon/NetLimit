## Verification
- `pnpm typecheck` → 0 errors
- `pnpm lint` → 0 errors, 0 warnings
- `pnpm test` → 142 passed (3 new: …), 0 failed, 0 skipped
- `pnpm build` → success
- Manual: ran dev server, submitted form at /signup with valid + invalid input; screenshots checked
- Regression test fails on `main` without the fix: confirmed
- **Not verified:** email delivery (no SMTP creds in this environment)
