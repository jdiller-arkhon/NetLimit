---
name: dependency-selection
description: Evaluate a library before adding it — necessity, maintenance health, adoption, bundle size, license, security history, types, API fit, and exit cost; verify the package name is real. Use whenever about to run npm/pnpm/yarn add, when choosing between libraries, when asked "what library should I use for X", or when reviewing a PR that adds dependencies.
---

# Dependency Selection

## Purpose
Every dependency is code you ship, trust, and maintain. Add few, choose well.

## Procedure
1. **Need it?** Check: platform APIs (Intl, `fetch`, `structuredClone`, `crypto`, URL, Temporal where available), framework built-ins (Next.js `next/image`, `next/font`, `after`), existing deps in the repo. Small utilities: write them.
2. **Verify the package is real and the right one**: exact name on npmjs.com, publisher/org, repo link matches, download counts plausible. Guard against typosquats and hallucinated names.
3. **Score candidates** with [scorecard.md](scorecard.md): maintenance (recent releases, issue response, bus factor), adoption, bundle size (bundlephobia/pkg-size; tree-shakable ESM), TypeScript types (built-in), license (MIT/Apache/BSD OK; flag GPL/AGPL/unknown for user), security (`npm audit`, Socket/Snyk advisories, OpenSSF Scorecard), API fit, runtime support (Node/edge/browser), exit cost.
4. **Check install scripts** (`npm view <pkg> scripts`) — postinstall in an unknown package is a red flag. pnpm 10+ blocks dependency lifecycle scripts by default unless allowed (verify for installed pnpm).
5. **Install pinned via lockfile**, as dev dep if build-only. Record the reasoning in the PR (and an ADR for foundational choices: ORM, auth, state, UI kit).
6. **Wrap** volatile third-party APIs behind a small local module when they're used widely.

## Don't
- No adding a dep for one trivial function; no unmaintained (> 1–2 yrs no release with open security issues) packages; no copying install commands from blogs without checking names.

## Verification checklist
- [ ] Built-in/existing alternative ruled out
- [ ] Name/publisher verified on registry
- [ ] Scorecard filled; license acceptable
- [ ] Audit clean after install; bundle impact measured for client deps

## Common failure modes
- Two libraries for the same job; heavy client deps (moment-like) bloating bundles; abandoned packages blocking framework upgrades.

Last verified: 2026-11-29 — Sources: docs.npmjs.com (npm view, audit); pnpm.io (onlyBuiltDependencies / lifecycle script policy — exact default per version not re-verified); securityscorecards.dev (OpenSSF Scorecard); OWASP Top 10:2025 A03.
