---
name: research-current-practices
description: Verify fast-moving facts (library versions, APIs, deprecations, best practices) against official docs and registries instead of memory, and cite sources. Use before choosing or upgrading a library, using an API you haven't verified this session, writing config for a framework (Next.js, React, Tailwind, TypeScript, ORMs, auth libs, AI SDKs), or when a user asks "what's the current/best way to…".
---

# Research Current Practices

## Purpose
Training data ages; frameworks ship breaking changes quarterly. Memory is a hypothesis to verify, not a source.

## Procedure
1. **Identify volatile claims** in what you're about to write: version numbers, function signatures, config keys, defaults, "recommended" patterns, CLI flags.
2. **Check what the project actually uses first**: `package.json`, lockfile, `node_modules/<pkg>/package.json`, and the package's own `.d.ts` types — these are ground truth for *this* repo.
3. **Check the registry** for latest: `npm view <pkg> version`, `npm view <pkg> time --json | tail`, `npm view <pkg> deprecated`.
4. **Read primary sources** in this priority: official docs → official changelog/release blog → GitHub releases/issues → RFCs. Blog posts only as leads, never as authority. Next.js docs expose `nextjs.org/docs/llms.txt`; many libraries publish `llms.txt`.
5. **Check deprecations/migrations**: upgrade guides, codemods, "breaking changes" sections.
6. **Cite**: when you tell the user something version-sensitive, name the source and date. Record "Last verified" in docs/skills.
7. **If unverifiable** (offline, paywalled, conflicting): say so, state your best understanding labeled as unverified, and prefer the installed types.

Source-priority and query cheat sheet: [sources.md](sources.md).

## Do
- Match docs to the *installed* major version, not the latest, unless upgrading.
- Use a standard web search first; escalate to deeper research only for niche/conflicting results.

## Don't
- Don't copy APIs from a tutorial without checking the installed version exports them.
- Don't cite secondary aggregators as fact when they disagree with the registry.
- Don't silently upgrade majors as a side effect.

## Verification checklist
- [ ] Every version/API claim checked against repo, registry, or official docs
- [ ] Sources cited with date
- [ ] Unverified items labeled

## Common failure modes
- Using removed APIs (e.g. sync `cookies()` / `params` in Next 16, single-arg `revalidateTag`).
- Mixing docs from two majors (Tailwind v3 `tailwind.config.js` patterns in a v4 CSS-first project).

Last verified: 2026-11-29 — Sources: npm registry (`npm view`), nextjs.org/blog/next-16, nextjs.org/docs/llms.txt.
