```
# single app
src/
  app/(marketing)/page.tsx  app/(app)/dashboard/page.tsx  app/api/webhooks/stripe/route.ts
  modules/booking/…  components/ui/…  server/db.ts  lib/format.ts
# monorepo
apps/web  apps/admin  apps/worker
packages/ui  packages/db  packages/config-typescript  packages/config-eslint
pnpm-workspace.yaml  turbo.json
```
turbo.json:
```json
{ "tasks": {
  "build": { "dependsOn": ["^build"], "outputs": [".next/**", "!.next/cache/**", "dist/**"] },
  "test": { "dependsOn": ["^build"] }, "lint": {}, "typecheck": { "dependsOn": ["^build"] } } }
```
