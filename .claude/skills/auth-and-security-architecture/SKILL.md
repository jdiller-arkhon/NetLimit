---
name: auth-and-security-architecture
description: Design authentication and authorization — sessions vs tokens, OAuth 2.x/OIDC flows, passkeys, MFA, authorization models (RBAC/ABAC/ReBAC), multi-tenancy isolation, secrets management, and threat modeling (STRIDE). Use when adding login/signup, choosing an auth provider or library, protecting routes/data, designing roles/permissions, handling API keys or secrets, or when asked to threat-model.
---

# Auth and Security Architecture

## Purpose
Get identity and access right at the architecture level; most breaches are broken access control (OWASP 2025 #1).

## Procedure
1. **Threat model first** (STRIDE, 30 min): assets, actors, trust boundaries, entry points; list top threats and mitigations. ([threat-model.md](threat-model.md))
2. **Buy vs build authn**: use a maintained library/provider (e.g. Auth.js/Better Auth-style libraries, or hosted: Clerk, Auth0, WorkOS, Supabase/Neon Auth). Never hand-roll password hashing, token signing, or OAuth flows. Verify the library's current maintenance status and version before choosing.
3. **Sessions for web apps**: server-side or encrypted session in `HttpOnly; Secure; SameSite=Lax` cookie; rotate on login/privilege change; absolute + idle timeouts. JWTs mainly for service-to-service or short-lived access tokens; never store tokens in `localStorage`.
4. **OAuth/OIDC**: Authorization Code + PKCE for all clients; validate `state`, `nonce`, issuer, audience. OAuth 2.1 consolidates these practices (verify its RFC status).
5. **Credentials**: offer passkeys (WebAuthn); passwords hashed with Argon2id (or scrypt/bcrypt per OWASP params); MFA for admins; rate-limit + lockout signals on auth endpoints; breached-password check.
6. **Authorization**: central policy functions (`can(user, action, resource)`) called at the **data access layer**, not only in UI or proxy. RBAC to start; add ABAC/ReBAC (e.g. OpenFGA/Zanzibar-style) when sharing/hierarchies appear. Deny by default.
7. **Multi-tenancy**: tenant ID on every row + enforced in queries (Postgres RLS as defense-in-depth).
8. **Secrets**: in a secrets manager/platform env, never in git; distinct per environment; rotate; least privilege; scan with gitleaks/GitHub secret scanning.

## Don't
- Don't rely on hidden UI or `proxy.ts` for authorization. Don't put secrets in `NEXT_PUBLIC_*`. Don't log tokens.

## Verification checklist
- [ ] Threat model written for the feature
- [ ] Every data access path checks authz (tested with a second user → 403/404)
- [ ] Cookies flags correct; session rotation on login
- [ ] Secrets scanned; none client-exposed

## Common failure modes
- IDOR: `/api/invoices/123` returns another tenant's invoice.
- Server Actions without authz (they're callable endpoints).

Last verified: 2026-11-29 — Sources: OWASP Top 10:2025 (owasp.org/Top10/2025); OWASP ASVS 5.0 & Cheat Sheets (Authentication, Session Management, Password Storage); RFC 9700 (OAuth 2.0 Security BCP); W3C WebAuthn Level 3. OAuth 2.1 final-RFC status not verified today.
