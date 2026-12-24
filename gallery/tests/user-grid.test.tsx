// Source grid spans include the sixteen-point gutter at phone, tablet and desktop widths.
import { test, open, expect } from "nsh/test";
for (const width of [390, 768, 1100]) {
  test(`user bubbles use measured nine and ten column spans at ${width}pt`, async () => {
    using app = await open("fixtures/user-grid.tsx", { width, height: 1400 });
    const column = app.layout("id:short-column")!;
    const short = app.layout("id:short")!;
    expect(Math.abs(short.width - (((column.width + 16) * 9) / 12 - 16))).toBeLessThanOrEqual(1);
    expect(short.x + short.width).toBe(column.x + column.width);
    const long = app.layout("id:long")!;
    const expected = ((column.width + 16) * 10) / 12 - 16;
    expect(Math.abs(long.width - expected)).toBeLessThanOrEqual(1);
    expect(app.accessibility("role:button[Show all]")?.expanded).toBe(false);
    await app.press("role:button[Show all]");
    expect(Math.abs(app.layout("id:long")!.width - expected)).toBeLessThanOrEqual(1);
    expect(app.layout("id:long:content")!.height).toBeGreaterThan(168);
  });
}
