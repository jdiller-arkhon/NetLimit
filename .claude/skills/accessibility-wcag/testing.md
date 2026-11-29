```ts
// e2e/a11y.spec.ts
import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
for (const path of ["/", "/services", "/book"]) {
  test(`a11y ${path}`, async ({ page }) => {
    await page.goto(path);
    const results = await new AxeBuilder({ page }).withTags(["wcag2a","wcag2aa","wcag21aa","wcag22aa"]).analyze();
    expect(results.violations).toEqual([]);
  });
}
```
Manual keyboard script: Tab through page → every interactive element reachable, focus visible, order logical → open/close dialog with Enter/Esc, focus returns → submit form empty, focus moves to first error, error text read.
