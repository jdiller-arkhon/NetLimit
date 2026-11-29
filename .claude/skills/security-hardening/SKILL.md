---
name: security-hardening
description: Harden web app code against the OWASP Top 10:2025 — access control, misconfiguration, supply chain, crypto, injection, insecure design, auth, integrity, logging, and exceptional-condition handling — including XSS, CSRF, SSRF, input validation, Content Security Policy, security headers, rate limiting, file uploads, and dependency auditing. Use when writing any endpoint, Server Action, form, file upload, URL fetch, HTML rendering, or before release; triggers include "secure", "vulnerability", "XSS", "CSP", "audit", "pentest", "OWASP".
---

# Security Hardening

## Purpose
Close common vulnerability classes by default in every change, not in a pre-release scramble.

## Procedure (map to OWASP Top 10:2025)
1. **A01 Broken Access Control**: server-side authz per resource on every route handler & Server Action; deny by default; test with a second user (IDOR).
2. **A02 Security Misconfiguration**: security headers (CSP, HSTS, `X-Content-Type-Options`, `Referrer-Policy`, `frame-ancestors`), no debug/verbose errors in prod, least-privilege DB users, CORS allowlist. See [headers.md](headers.md).
3. **A03 Software Supply Chain Failures**: lockfile committed, `pnpm audit`/`npm audit`, Dependabot/Renovate, pin GitHub Actions to SHAs, verify new packages (see `dependency-selection`), beware hallucinated/typosquatted names.
4. **A04 Cryptographic Failures**: TLS everywhere; Argon2id for passwords; platform crypto (`crypto.randomUUID`, `crypto.subtle`); never roll your own.
5. **A05 Injection**: parameterized queries/ORM (no string-built SQL; careful with raw `sql` helpers); React escapes by default — avoid `dangerouslySetInnerHTML`, sanitize with DOMPurify if unavoidable; no `eval`/`new Function`; validate & encode for shell, paths, headers.
6. **A06 Insecure Design**: threat model features (see `auth-and-security-architecture`); rate limits and business-logic abuse cases (coupon reuse, enumeration).
7. **A07 Authentication Failures**: use vetted auth lib; MFA/passkeys; session rotation; generic login errors; brute-force throttling.
8. **A08 Software/Data Integrity Failures**: verify webhook signatures; signed artifacts; no unsafe deserialization.
9. **A09 Logging & Alerting Failures**: log authn/authz failures and admin actions (no secrets); alert on anomalies.
10. **A10 Mishandling of Exceptional Conditions**: fail closed; catch at boundaries; generic messages to users; never leave partial state (transactions).
- **CSRF**: Server Actions compare Origin/Host; for custom route handlers using cookies, verify Origin and use `SameSite=Lax`+ tokens where needed.
- **SSRF**: for user-supplied URLs, allowlist hosts/schemes, resolve and block private/link-local IPs, disable redirects or re-validate, set timeouts.
- **Uploads**: size limits, type sniffing (magic bytes), store outside web root/object storage with random names, serve with `Content-Disposition`, scan if risky.

## Don't
- No secrets in client bundles/`NEXT_PUBLIC_*` or logs; no trusting client-side validation; no `unsafe-inline` scripts in CSP without nonces/hashes.

## Verification checklist
- [ ] Authz tests for cross-user access
- [ ] Headers verified on deployed response (`curl -I`)
- [ ] `audit` clean or exceptions documented
- [ ] Inputs validated with schemas; outputs encoded
- [ ] Secrets scan clean

## Common failure modes
- Relying on proxy/middleware for authz; SSRF via image/URL preview features; CSP so loose it's decorative.

Last verified: 2026-11-29 — Sources: owasp.org/Top10/2025 (A01–A10 names per OWASP and Qualys summary, Jun 2026); cheatsheetseries.owasp.org (XSS, CSRF, SSRF, File Upload); nextjs.org/docs (Content Security Policy guide, Server Actions security); MDN HTTP headers.
