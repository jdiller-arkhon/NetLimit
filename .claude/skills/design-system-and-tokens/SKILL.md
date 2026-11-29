---
name: design-system-and-tokens
description: Build and use a design system — semantic design tokens (color, type, space, radius, shadow, motion), Tailwind CSS v4 @theme tokens, light/dark theming, component variants, and reuse rules. Use when setting up styling for a project, adding colors/fonts/spacing, creating reusable components, theming or dark mode, or when you see hard-coded hex values, magic pixel numbers, or duplicated component styles.
---

# Design System and Tokens

## Purpose
One source of truth for visual decisions so the UI is consistent, themeable, and fast to build.

## Procedure
1. **Check the installed Tailwind** version. v4 (current: 4.3.x) is CSS-first: tokens live in CSS via `@theme`, no `tailwind.config.js` required. Don't apply v3 config patterns to a v4 project.
2. **Token tiers**: *primitive* (`--color-sand-100`), *semantic* (`--color-surface`, `--color-text-muted`, `--color-accent`, `--color-danger`), *component* only when needed. Components consume **semantic** tokens only.
3. **Scales**: type scale (modular, ~1.2–1.25 ratio, fluid with `clamp()` for display sizes), spacing on a 4px base, limited radii (2–3), elevation (2–4 shadows), motion durations/easings.
4. **Color**: define in OKLCH for perceptual consistency; ensure every text/background pair meets WCAG contrast (4.5:1 body, 3:1 large text & UI components). Dark mode = remap semantic tokens, not invert.
5. **Components**: build on accessible primitives (Radix/React Aria/Base UI-style headless libs, or shadcn/ui copied components) and express variants with a variant helper (e.g. `cva`/`tailwind-variants`) + `tailwind-merge`/`cn`.
6. **Document** tokens and components (Storybook or a `/design` route) with all variants and states.

Token starter: [tokens.css](tokens.css).

## Do
- Name tokens by role, not appearance (`--color-accent`, not `--color-pink`).
- Add a new token only when an existing one can't express the intent.

## Don't
- No hard-coded hex/px in components; no arbitrary values (`text-[13px]`) without a reason; no one-off component copies.

## Verification checklist
- [ ] Components use semantic tokens only (grep for `#[0-9a-f]{3,6}` and `-\[` arbitrary values)
- [ ] Light and dark both pass contrast
- [ ] Each component documented with variants and states

## Common failure modes
- Token explosion (50 grays); dark mode as afterthought; mixing v3 and v4 Tailwind syntax.

Last verified: 2026-11-29 — Sources: tailwindcss.com/docs (v4 `@theme`, theme variables); tailwindcss.com/blog (v4.0, v4.1); npm registry tailwindcss 4.3.5; W3C Design Tokens Community Group format (designtokens.org — spec status not verified today); WCAG 2.2 SC 1.4.3 / 1.4.11.
