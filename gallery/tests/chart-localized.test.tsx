// Narrow localized data and axis labels stay readable at both source reader sizes.
import { test, open, expect } from "nsh/test";
for (const size of [16, 20.5714])
  test(`native usage localizes labels, dates and values at reader size ${size}`, async () => {
    const app = await open("fixtures/chart-localized.tsx", { platform: "macos" });
    await app.press(`role:button[Reader ${size}]`);
    await app.press("role:button[30 日]");
    expect(app.count("label:期間")).toBe(1);
    expect(app.count("role:table[使用量 30d] >> role:row")).toBe(31);
    expect(app.texts()).toContain("合計");
    expect(app.texts()).toContain("10月8日");
    expect(app.texts()).toContain("200万");
    const card = app.layout("id:usage")!;
    expect(card.width).toBe(320);
    const axis = app.layout("id:usage-y-axis")!;
    expect(axis.x).toBeGreaterThanOrEqual(card.x);
    expect(axis.x + axis.width).toBeLessThanOrEqual(card.x + card.width);

    try {
      await app.screenshot(`out/chart-localized-${size}.png`);
    } catch (e) {
      if (!String(e).includes("a screenshot needs a real platform")) throw e;
    }
  });
