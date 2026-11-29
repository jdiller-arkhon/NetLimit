---
name: accessibility-wcag
description: Build and verify accessible UI to WCAG 2.2 AA — semantic HTML, keyboard operability, focus management, contrast, target size, forms and errors, ARIA only when necessary, and testing with axe, Playwright, and screen readers. Use for every UI component or page, forms, modals/dialogs, menus, custom widgets, images/media, and when asked about a11y, WCAG, ADA, screen readers, or keyboard support.
---

# Accessibility (WCAG 2.2 AA)

## Purpose
Everyone can perceive, operate, and understand the UI. Accessibility is a correctness requirement, not polish.

## Procedure
1. **Semantic HTML first**: `button` for actions, `a href` for navigation, `label` for inputs, landmarks (`header/nav/main/footer`), one `h1`, ordered headings, lists, tables for tabular data.
2. **Keyboard**: everything operable with Tab/Shift+Tab/Enter/Space/Esc/arrows; logical order; no traps; skip link to main.
3. **Focus**: visible focus indicator (`:focus-visible`, ≥3:1 contrast); not obscured by sticky headers (2.4.11); move focus into dialogs and restore on close; announce route changes in SPAs.
4. **Contrast**: text 4.5:1 (3:1 large); UI components and graphics 3:1.
5. **Target size**: ≥ 24×24 CSS px (2.5.8); aim for 44×44 on touch.
6. **Forms**: visible labels; instructions before inputs; errors identified in text, linked via `aria-describedby`, focus first error on submit; don't rely on color alone; `autocomplete` attributes; accessible authentication (no cognitive puzzles, allow paste/password managers — 3.3.8); don't ask for re-entry of info (3.3.7).
7. **ARIA**: only when no native element fits; follow the WAI-ARIA APG pattern exactly. Prefer headless libs (Radix, React Aria) for complex widgets.
8. **Media**: alt text conveys purpose (empty `alt=""` for decorative); captions for video; no autoplay with sound; respect `prefers-reduced-motion`.
9. **Test**: automated (axe via `@axe-core/playwright`, eslint-plugin-jsx-a11y) catches ~30–40%; then manual keyboard pass and a screen reader pass (VoiceOver/NVDA) on key flows. See [testing.md](testing.md).

## Don't
- No `div onClick`; no `outline: none` without replacement; no placeholder-as-label; no `aria-label` on non-interactive divs to "fix" things; no positive `tabindex`.

## Verification checklist
- [ ] axe: 0 serious/critical violations on each page/state
- [ ] Full keyboard walkthrough of key flows
- [ ] Contrast checked in light and dark
- [ ] Dialog/menu focus behavior verified
- [ ] Screen-reader spot check of forms and dynamic updates

## Common failure modes
- Custom selects/modals without APG keyboard behavior; toast/validation messages not announced (use `role="status"`/`aria-live`).

Last verified: 2026-11-29 — Sources: w3.org/TR/WCAG22 (W3C Recommendation; new SCs 2.4.11, 2.5.7, 2.5.8, 3.2.6, 3.3.7, 3.3.8); w3.org/WAI/ARIA/apg; github.com/dequelabs/axe-core. WCAG 3.0 remains a Working Draft (not a conformance target) — status not re-checked today.
