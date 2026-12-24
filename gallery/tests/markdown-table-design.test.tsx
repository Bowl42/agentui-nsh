// Pins Markdown table typography and compact actions separately from standalone TablePreview.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("Markdown tables use muted small headings and icon actions " + colorScheme, async () => {
    using app = await open("./fixtures/markdown-table-design.tsx", {
      platform: "macos",
      width: 700,
      height: 500,
      colorScheme,
    });
    expect(app.spanStyle("text:Chunk").fontSize).toBe(12);
    expect(app.spanStyle("text:Chunk").fontWeight).toBe(500);
    expect(app.spanStyle("text:Chunk").color).toBe(app.spanStyle("text:Muted reference").color);
    expect(app.spanStyle("text:index.js").fontSize).toBe(14);
    expect(app.spanStyle("text:3 rows · 3 columns").fontSize).toBe(12);
    expect(app.spanStyle("text:3 rows · 3 columns").color).toBe(app.spanStyle("text:Muted reference").color);
    const expand = app.layout("role:button[Full screen]")!;
    const copy = app.layout("role:button[Copy table]")!;
    expect(expand.width).toBe(28);
    expect(expand.height).toBe(28);
    expect(copy.width).toBe(28);
    expect(copy.height).toBe(28);
    expect(app.texts()).not.toContain("Full screen");
    for (const cell of ["412 KB", "123,456,789,012.00"])
      expect(app.layout(`text:${cell}`)!.height).toBe(app.spanStyle(`text:${cell}`).lineHeight);
    if (!(await isHeadless())) await app.screenshot(`out/markdown-table-design-${colorScheme}.png`);
    await app.hover("role:button[Full screen]");
    await app.waitFor("text:Full screen");
    await app.press("role:button[Full screen]");
    await app.waitFor("role:dialog");
    expect(app.spanStyle("role:dialog >> text:Chunk").fontSize).toBe(12);
    expect(app.spanStyle("role:dialog >> text:Chunk").color).toBe(app.spanStyle("text:Muted reference").color);
  });
