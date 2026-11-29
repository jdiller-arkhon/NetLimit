# Streaming route (Next.js, Anthropic SDK) — verify API shape against installed SDK types
```ts
import Anthropic from "@anthropic-ai/sdk";
const client = new Anthropic(); // ANTHROPIC_API_KEY from env (server only)
export async function POST(req: Request) {
  const user = await requireSession();
  const { message } = Input.parse(await req.json());
  await enforceQuota(user.id);
  const stream = client.messages.stream({
    model: process.env.CLAUDE_MODEL!,   // configured, looked up from docs
    max_tokens: 1024,
    system: SYSTEM_PROMPT_V3,
    messages: [{ role: "user", content: message }],
  });
  return new Response(stream.toReadableStream());
}
```
# Injection hygiene
- Wrap untrusted content in clearly delimited blocks; tell the model it is data.
- Tools: allowlist actions, scope to the user's tenant, validate args with zod, require confirmation for writes/sends/payments.
- Never auto-follow URLs from model output on the server (SSRF).
# Eval loop
dataset.jsonl → run → score (exact match / rubric via LLM-judge with spot human checks) → compare to baseline → gate in CI.
