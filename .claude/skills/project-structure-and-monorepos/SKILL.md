---
name: project-structure-and-monorepos
description: Organize folders and workspaces — Next.js app layout conventions, when to adopt a monorepo, pnpm workspaces, Turborepo task pipelines and caching, shared packages (ui, config, db), TypeScript project references, and enforcing package boundaries. Use when starting a project, adding a second app or shared package, reorganizing folders, or configuring build tooling.
---

# Project Structure and Monorepos

## Purpose
A structure that makes the right place for code obvious and wrong dependencies impossible.

## Procedure
1. **Single app first**. Adopt a monorepo when there are ≥2 deployables sharing code (web + admin, app + worker, app + mobile) or shared packages with independent tests.
2. **Single Next.js app layout** ([layouts.md](layouts.md)): `src/app` (routes only, thin), `src/modules` or `src/features` (domain logic), `src/components/ui` (design system), `src/lib` (generic utils), `src/server` (server-only code). Colocate tests next to code. Use route groups `(marketing)`, `(app)` and private folders `_components`.
3. **Monorepo**: pnpm workspaces + Turborepo. `apps/*` deployables, `packages/*` libraries (`ui`, `db`, `config-eslint`, `config-typescript`, domain packages). Internal packages export TS source via `exports` (JIT) or build with `tsup` when needed.
4. **Pipelines**: `turbo.json` tasks with `dependsOn: ["^build"]`, declared `outputs`, `inputs`; remote cache in CI.
5. **Boundaries**: each package declares its deps explicitly (no phantom deps — pnpm enforces); apps never import from other apps; use ESLint boundary rules or Turborepo boundaries feature (verify status).
6. **Shared config**: one `tsconfig` base (strict) extended per package; one lint/format config.
7. **Versions**: single version policy for core deps (React, TS) via `pnpm` catalogs or syncpack.

## Don't
- Don't create `utils/` dumping grounds; name by domain. Don't put business logic in `app/` route files. Don't monorepo prematurely.

## Verification checklist
- [ ] Routes thin; logic in modules
- [ ] Workspace graph acyclic; boundary lint passes
- [ ] `turbo run build test lint` cached correctly (second run hits cache)

## Common failure modes
- Circular package deps; mismatched React versions causing invalid hook calls; cache misses from undeclared env inputs.

Last verified: 2026-11-29 — Sources: nextjs.org/docs (project structure, route groups, private folders); turborepo.com/docs; pnpm.io/workspaces & catalogs; npm registry (turbo 2.11.13, pnpm 12.23.0).
