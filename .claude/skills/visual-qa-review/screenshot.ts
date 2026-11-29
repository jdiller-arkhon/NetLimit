// Run: npx tsx .claude/skills/visual-qa-review/screenshot.ts http://localhost:3000 / /services
import { chromium } from "playwright";
const [base = "http://localhost:3000", ...routes] = process.argv.slice(2);
const widths = [375, 768, 1280, 1536];
const schemes = ["light", "dark"] as const;
(async () => {
  const browser = await chromium.launch();
  for (const scheme of schemes) for (const width of widths) {
    const page = await browser.newPage({ viewport: { width, height: 900 }, colorScheme: scheme, reducedMotion: "reduce" });
    for (const r of routes.length ? routes : ["/"]) {
      await page.goto(base + r, { waitUntil: "networkidle" });
      await page.evaluate(() => document.fonts.ready);
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
      const name = `qa-${r.replace(/\W+/g, "_") || "home"}-${width}-${scheme}.png`;
      await page.screenshot({ path: `.qa/${name}`, fullPage: true });
      console.log(name, overflow ? "OVERFLOW!" : "ok");
    }
    await page.close();
  }
  await browser.close();
})();
