# Outbox
```sql
create table outbox (
  id uuid primary key, topic text not null, payload jsonb not null,
  created_at timestamptz not null default now(), published_at timestamptz
);
```
In the business transaction: `insert into orders …; insert into outbox …;` — commit once.
Relay: `select … from outbox where published_at is null order by created_at limit 100 for update skip locked` → publish → set `published_at`.

# Idempotent consumer
```sql
create table processed_messages (message_id text primary key, processed_at timestamptz default now());
```
In one transaction: `insert into processed_messages values ($id) on conflict do nothing returning 1` → if no row, skip; else apply effect.

# Webhook receive (Next.js route handler)
```ts
export async function POST(req: Request) {
  const raw = await req.text();                     // raw body for signature
  const evt = verifySignature(raw, req.headers);    // throws on bad sig / old timestamp
  await db.insert(inbox).values({ id: evt.id, payload: evt }).onConflictDoNothing();
  return new Response(null, { status: 200 });       // process inbox async
}
```
