---
name: visual-qa-review
description: Final-pass visual QA — screenshot the UI with Playwright at multiple viewports and themes, then check alignment, spacing consistency, typography, contrast, states, overflow, and responsiveness before calling UI work done. Use after building or changing any UI, before presenting a page/component to the user, and when asked to "check how it looks", "polish", "QA the design", or "take a screenshot".
---

# Visual QA Review

## Purpose
Code that compiles can still look broken. Look at the actual pixels.

## Procedure
1. Start the app (dev or `next build && next start` for production-accurate rendering).
2. **Capture** with Playwright: each changed route × viewports (375, 768, 1280, 1536) × themes (light/dark) × key states (empty, loading, error, filled, hover/focus where relevant). Script: [screenshot.ts](screenshot.ts). Use deviceScaleFactor 1 for your own review, 2 for images the user will see.
3. **Look at every screenshot** (Read the image files). Use the checklist below; note issues with coordinates/elements.
4. **Measure, don't eyeball** suspicious spots: `page.evaluate` for computed styles, bounding boxes for alignment, `scrollWidth > clientWidth` for overflow.
5. Run axe on the same states (see `accessibility-wcag`).
6. Fix, recapture, compare. For ongoing projects, add Playwright `toHaveScreenshot()` visual regression for stable pages.

## Checklist
- Alignment: left edges line up; baseline/center alignment in rows; icons optically centered
- Spacing: consistent gaps per the scale; section rhythm; no cramped or orphaned elements
- Typography: correct fonts loaded (no FOUT fallback), hierarchy clear, no widows in headings, measure ≤ 75ch
- Color & contrast: tokens used; contrast passes in both themes; focus rings visible
- Responsiveness: no horizontal scroll; no clipped text; images crop well; nav usable on mobile
- States: hover/focus/active/disabled; loading skeletons match layout; empty/error designed
- Content: no lorem ipsum, broken images, "undefined", or raw IDs
- Consistency: buttons, radii, shadows, icon sizes match the system

## Don't
- Don't declare UI done from code alone. Don't only check desktop. Don't ignore dark mode if supported.

## Verification checklist
- [ ] Screenshots captured for each route × viewport × theme × state
- [ ] Every image viewed; issues fixed and re-captured
- [ ] No overflow measured at 320/375px

## Common failure modes
- Fonts not loaded in screenshot (wait for `document.fonts.ready`); animations captured mid-transition (disable via `reducedMotion: "reduce"`).

Last verified: 2026-11-29 — Sources: playwright.dev/docs (screenshots, visual comparisons, emulation); npm registry @playwright/test 1.65.1.
