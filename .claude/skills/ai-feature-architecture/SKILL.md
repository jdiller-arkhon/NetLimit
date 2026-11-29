---
name: ai-feature-architecture
description: Architect LLM-powered features — model selection, streaming, tool use, structured output, RAG, prompt management and versioning, evals, cost/latency controls, guardrails, and prompt-injection defense. Use when adding chat, summarization, extraction, agents, semantic search, AI assistants, or any call to Claude/LLM APIs; triggers include "AI feature", "LLM", "RAG", "embeddings", "agent", "chatbot", "prompt".
---

# AI Feature Architecture

## Purpose
Build AI features that are reliable, measurable, affordable, and safe — treating the model as an untrusted, probabilistic dependency.

## Procedure
1. **Define the task and eval first**: inputs, desired outputs, failure costs. Build a small golden dataset (20–100 cases) and a scoring method before tuning prompts.
2. **Model choice**: start with the most capable current model for quality baseline, then step down for cost/latency where evals allow. Look up current model IDs and pricing in official docs (for Claude: docs.claude.com / the `claude-api` skill) — never from memory.
3. **Integration**: server-side only (keys never in client). Use the official SDK (`@anthropic-ai/sdk`) or a provider-agnostic layer (Vercel AI SDK `ai`) consistently. Stream responses to the UI for anything user-facing.
4. **Structured output**: define JSON schema/zod; use tool/structured-output features; validate and handle parse failures.
5. **Tool use / agents**: small, well-described tools with validated inputs; enforce authz *inside* tools (the model acts with the user's permissions, not more); cap iterations and spend; log every tool call.
6. **RAG**: chunk by structure, store embeddings (pgvector) with source metadata; hybrid search (vector + keyword) + rerank; cite sources in answers; evaluate retrieval separately (recall@k).
7. **Prompts as code**: versioned files, templated, reviewed, tied to eval results. Use prompt caching for long static prefixes.
8. **Cost/latency**: token budgets, max_tokens, caching, batching for offline jobs, timeouts, per-user rate limits/quotas, usage metering.
9. **Guardrails & injection defense**: treat all retrieved/user content as data; separate instructions from data; least-privilege tools; require human confirmation for consequential actions; output filtering for PII/secrets; never let model output reach `eval`, SQL, or HTML unescaped.
10. **Observe**: log prompts/outputs (with privacy controls), latency, tokens, cost, eval scores over time.

Details: [patterns.md](patterns.md).

## Don't
- Don't ship without an eval. Don't give agents broad credentials. Don't trust model output as validated data.

## Verification checklist
- [ ] Golden set + automated eval passing threshold
- [ ] Model IDs/pricing verified from official docs today
- [ ] Output schema-validated; failure path handled
- [ ] Tools enforce authz; consequential actions confirmed by human
- [ ] Spend/rate limits in place

## Common failure modes
- Indirect prompt injection via retrieved documents/web pages; runaway agent loops; silent quality regression after prompt or model change.

Last verified: 2026-11-29 — Sources: docs.claude.com (tool use, structured outputs, prompt caching, streaming); OWASP Top 10 for LLM Applications 2025 (genai.owasp.org); npm registry (@anthropic-ai/sdk 1.14.0, ai 7.0.x). Model IDs intentionally not hard-coded — look up at use time.
