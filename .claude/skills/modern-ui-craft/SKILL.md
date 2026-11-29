---
name: modern-ui-craft
description: Produce distinctive, polished, non-generic interfaces — commit to a clear aesthetic direction that fits the brand, then execute typography, spacing rhythm, hierarchy, color, layout, imagery, and purposeful motion with precision. Use when building landing pages, marketing sites, dashboards, any new screen or component, redesigns, or when output risks looking templated ("make it look good", "modern", "beautiful", "premium", "on-brand").
---

# Modern UI Craft

## Purpose
Avoid the default AI look (centered hero, purple gradient, three feature cards, generic icons). Design with intent.

## Procedure
1. **Brief**: who is the audience, what's the brand personality (3 adjectives), what's the one action the page must drive? For a personal-brand/stylist site, for instance: editorial, warm, confident — imagery-led.
2. **Commit to a direction** — write one sentence: e.g. "Editorial fashion magazine: serif display type, generous whitespace, asymmetric image grids, warm neutrals with one accent." Reference real-world genres (editorial, Swiss, brutalist, luxury, playful) — not other templates.
3. **Typography first**: 1–2 families max (display + text); establish a scale; body 16–18px, line-height 1.5–1.7, measure 60–75ch; tight tracking on large display, never on small text. Use variable fonts via `next/font`.
4. **Spacing rhythm**: one base unit; larger gaps between sections than within; align to a grid; let whitespace do the grouping (proximity) before borders/boxes.
5. **Hierarchy**: one focal point per view; contrast via size, weight, color — pick two, not all three. Primary action visually dominant; secondary quieter.
6. **Color**: mostly neutrals + one accent used sparingly for meaning/action; tint neutrals toward the brand hue; check contrast.
7. **Layout**: use the grid deliberately — asymmetry, overlap, full-bleed imagery, varied section rhythms. Avoid card soup.
8. **Imagery**: real, high-quality, consistently treated (crop, color grade); `next/image` with correct `sizes`; meaningful alt text.
9. **Motion**: purposeful (orientation, feedback, continuity), 150–300ms UI, ease-out for enter; respect `prefers-reduced-motion`. React 19.3 `<ViewTransition>` is stable for route/state transitions — verify against installed React.
10. **Details**: hover/focus/active states, optical alignment of icons, consistent radii, balanced text (`text-wrap: balance` on headings, `pretty` on paragraphs), favicon/OG images.

Anti-patterns and polish list: [checklist.md](checklist.md).

## Don't
- No gratuitous gradients, glassmorphism, or emoji-icons by default; no lorem ipsum in delivered work; no more than 2 typefaces; no centered-everything.

## Verification checklist
- [ ] Direction sentence written and visibly followed
- [ ] Type scale & spacing scale applied consistently
- [ ] Single clear focal point/primary action per view
- [ ] Screenshots reviewed at mobile and desktop (`visual-qa-review`)

## Common failure modes
- Generic SaaS template look regardless of brand; inconsistent spacing; too many accent colors; motion that delays users.

Last verified: 2026-11-29 — Sources: react.dev/blog (React 19.3, Sep 2026: ViewTransition stable — per release notes snippet, details not fully read); nextjs.org/docs (`next/font`, `next/image`); MDN `text-wrap`; Refactoring UI (Wathan & Schoger) principles. Aesthetic guidance is judgment-based, not versioned.
