---
name: responsive-and-adaptive-design
description: Mobile-first responsive layouts — fluid type and spacing with clamp(), CSS grid/flex, container queries for component-level responsiveness, responsive images, viewport units (dvh/svh), safe areas, touch targets, and input-mode adaptation. Use when building any layout or component that must work across phones, tablets, and desktops, fixing overflow/breakpoint bugs, or when asked about mobile, responsive, breakpoints, or container queries.
---

# Responsive and Adaptive Design

## Purpose
One codebase that feels native at 320px and at 1920px.

## Procedure
1. **Mobile-first**: base styles for small screens; add `sm:/md:/lg:` (min-width) enhancements.
2. **Fluid by default**: `clamp()` for display type and section spacing; `minmax()`/`auto-fit` grids; `max-width` + `ch` measure for text. Fewer breakpoints, chosen where *content* breaks.
3. **Container queries** for reusable components that live in varied widths (Tailwind v4 has built-in `@container` and `@sm:` variants). Viewport queries for page layout.
4. **Viewport units**: use `dvh`/`svh` instead of `100vh` on mobile; `env(safe-area-inset-*)` for notches with `viewport-fit=cover`.
5. **Images**: `next/image` with accurate `sizes`; art direction via `<picture>` when crops differ; avoid layout shift (dimensions/aspect-ratio).
6. **Touch & input**: targets ≥ 44px on touch (WCAG min 24px); `@media (hover: hover)` for hover-only affordances; no hover-only critical info; `inputmode`/`type` for correct mobile keyboards.
7. **Tables & dense data**: responsive strategies (stack to cards, horizontal scroll with visible affordance, column priority).
8. **Test** at 320, 375, 768, 1024, 1280, 1536+ and with 200% zoom / text-only zoom; landscape phone.

## Don't
- No fixed widths on containers; no `overflow-x: hidden` on body to hide bugs; no device-specific breakpoints (iPhone X…).

## Verification checklist
- [ ] No horizontal scroll at 320px
- [ ] Reflow at 400% zoom (WCAG 1.4.10) without loss
- [ ] Screenshots at ≥3 widths reviewed
- [ ] Touch targets sized; no hover-only functionality

## Common failure modes
- `100vh` hero cut off by mobile browser bars; long words/URLs overflowing (use `overflow-wrap: anywhere`); images downloading desktop sizes on mobile.

Last verified: 2026-11-29 — Sources: MDN (container queries, dynamic viewport units, `env()`); tailwindcss.com/docs/responsive-design (v4 container queries built-in); web.dev/learn/design; WCAG 2.2 SC 1.4.10, 2.5.8.
