# Next.js 16 patterns

## Server component + cached data
```tsx
// app/products/page.tsx
import { Suspense } from "react";
import { getProducts } from "@/server/products";
export default async function Page({ searchParams }: { searchParams: Promise<{ q?: string }> }) {
  const { q } = await searchParams;
  return (
    <Suspense fallback={<ProductsSkeleton />}>
      <ProductList q={q} />
    </Suspense>
  );
}
```
```ts
// server/products.ts
import "server-only";
import { cacheLife, cacheTag } from "next/cache";
export async function getProducts(q?: string) {
  "use cache";
  cacheLife("hours");
  cacheTag("products");
  return db.query.products.findMany({ /* … */ });
}
```

## Server Action with validation + authz + invalidation
```ts
"use server";
import { z } from "zod";
import { updateTag } from "next/cache";
const Input = z.object({ id: z.string().uuid(), name: z.string().min(1).max(120) });
export async function renameProduct(_prev: unknown, formData: FormData) {
  const session = await requireSession();               // authn
  const parsed = Input.safeParse(Object.fromEntries(formData));
  if (!parsed.success) return { ok: false, errors: parsed.error.flatten().fieldErrors };
  await assertCanEditProduct(session.user, parsed.data.id); // authz per resource
  await db.update(products).set({ name: parsed.data.name }).where(eq(products.id, parsed.data.id));
  updateTag("products");
  return { ok: true };
}
```
Client: `const [state, action, pending] = useActionState(renameProduct, null)`.

## proxy.ts
```ts
import { NextResponse, type NextRequest } from "next/server";
export default function proxy(req: NextRequest) {
  if (!req.cookies.has("session") && req.nextUrl.pathname.startsWith("/app"))
    return NextResponse.redirect(new URL("/login", req.url));
}
export const config = { matcher: ["/app/:path*"] };
```

## Decision table
| Need | Use |
|---|---|
| Render data | Server Component |
| Interactivity | Client Component leaf |
| Form/mutation from own UI | Server Action |
| Webhook / public API / mobile client | Route handler |
| Redirect/rewrite before render | proxy.ts |
| Cacheable read | `"use cache"` + `cacheTag` |
