| Option | Good for | Watch out |
|---|---|---|
| Vercel / Next-native host | Next.js, previews, edge CDN | function duration limits, cost at scale, vendor features |
| Containers (Fly, Railway, Render, Cloud Run, ECS) | workers, websockets, predictable runtime | you own scaling/health config |
| Kubernetes | many services, platform team exists | heavy operational cost — rarely first choice |
| Static export | marketing/content sites | no server features |

Dockerfile sketch (Next.js standalone):
```Dockerfile
FROM node:22-alpine AS deps
WORKDIR /app
COPY package.json pnpm-lock.yaml ./
RUN corepack enable && pnpm install --frozen-lockfile
FROM node:22-alpine AS build
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .
RUN corepack enable && pnpm build
FROM node:22-alpine
WORKDIR /app
ENV NODE_ENV=production
USER node
COPY --from=build --chown=node /app/.next/standalone ./
COPY --from=build --chown=node /app/.next/static ./.next/static
COPY --from=build --chown=node /app/public ./public
CMD ["node", "server.js"]
```
(Pin Node to the current LTS — verify at nodejs.org/en/about/previous-releases.)
