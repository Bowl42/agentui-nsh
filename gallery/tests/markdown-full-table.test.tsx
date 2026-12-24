// Verifies the source full-screen table sequence through native scrolling and keyboard actions.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("TableFullScreen keeps heading and size visible while reading later rows" + " " + colorScheme, async () => {
    using app = await open("./fixtures/markdown-full-table.tsx", { colorScheme, width: 900, height: 700 });
    await app.press("role:button[Full screen]");
    await app.waitFor("id:table-full-content");
    expect(app.count("text:60 rows · 3 columns")).toBe(2);
    expect(app.count("role:button[Copy table]")).toBe(2);
    expect(app.layout("id:table-full-content")!.height).toBeLessThan(700);
    const header = "id:table-full-heading";
    const before = app.layout(header)!.y;
    const row = "id:table-full-row-0";
    const rowBefore = app.layout(row)!.y;
    if (!(await isHeadless())) {
      await app.keyboard.press("down");
      await app.waitUntil(() => app.layout(row)!.y < rowBefore);
    }
    await app.scroll("id:table-full-content", 400);
    expect(Math.abs(app.layout(header)!.y - before)).toBeLessThan(1);
    expect(app.layout(row)!.y).toBeLessThan(rowBefore - 300);
    if (!(await isHeadless())) await app.screenshot(`out/markdown-full-${colorScheme}.png`);
    await app.keyboard.press("escape");
    await app.waitUntil(() => app.count("role:dialog") === 0);
    await app.wait(200); // Let the native modal release focus after its exit fade.
    await app.keyboard.press("enter");
    await app.waitFor("id:table-full-content");
  });
