---
name: cloud-infra-and-deployment
description: Choose hosting and deployment strategy — serverless vs containers, infrastructure as code, preview environments, environment parity, config/secrets, zero-downtime deploys, database migration ordering, and rollbacks. Use when setting up hosting (Vercel, AWS, GCP, Fly, Railway, self-host), Dockerizing, writing IaC (Terraform/OpenTofu/Pulumi/SST), configuring CI deploys, or planning a release/rollback.
---

# Cloud Infra and Deployment

## Purpose
Ship safely and repeatably; any deploy should be reversible in minutes.

## Procedure
1. **Choose platform by workload** ([options.md](options.md)): Next.js with standard needs → managed platform (Vercel or a host supporting Next adapters); long-running workers, websockets, heavy CPU → containers; strict compliance/cost control at scale → own cloud with IaC.
2. **IaC** for everything beyond a click-ops prototype: Terraform/OpenTofu, Pulumi, or SST. State remote + locked. Plan in CI, apply on merge.
3. **Containers**: multi-stage Dockerfile, non-root user, pinned base image digest, `output: "standalone"` for Next.js, healthcheck, minimal image; scan images.
4. **Environments**: dev / preview (per PR) / staging (optional) / prod. Same build artifact promoted across; differences only via env config. Preview envs get isolated DB branches (Neon/PlanetScale branching, or seeded ephemeral DB).
5. **Config & secrets**: validated at startup with a schema (zod) — fail fast on missing env vars. Secrets from platform/secret manager.
6. **Zero-downtime**: rolling/blue-green/canary; health + readiness checks; graceful shutdown (SIGTERM drain). DB migrations backward-compatible (expand/contract) and run **before** the code that needs them.
7. **Rollback**: one command/click to previous artifact; DB changes forward-fixed, not rolled back (hence expand/contract). Feature flags to decouple deploy from release.
8. **Post-deploy verification**: smoke tests + watch error rate/latency dashboards for N minutes; auto-rollback on SLO breach where supported.

## Don't
- Don't build different artifacts per environment. Don't run destructive migrations in the same deploy as the code change. Don't SSH-edit production.

## Verification checklist
- [ ] Infra in code, reviewed in PRs
- [ ] Env vars schema-validated at boot
- [ ] Preview env per PR with isolated data
- [ ] Rollback tested at least once
- [ ] Smoke tests run post-deploy

## Common failure modes
- Migration breaks old pods during rolling deploy; config drift between staging and prod; secrets baked into images.

Last verified: 2026-11-29 — Sources: nextjs.org/docs (self-hosting, `output: standalone`, Build Adapters API alpha in 16); docs.docker.com (multi-stage builds, best practices); opentofu.org; 12factor.net. Platform pricing/features not verified — check vendor docs.
