// Exercises the source full-screen table heading, action alignment, focus and dismissal sequence.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("FullScreen keeps the heading fixed and actions at the table edge" + " " + colorScheme, async () => {
    using app = await open("./fixtures/table-full-screen.tsx", { colorScheme, width: 900, height: 700 });
    await app.press("role:button[Full screen]");
    await app.waitFor("role:dialog[Deploys by region]");
    expect(app.count("text:80 rows · 3 columns")).toBe(2);
    expect(app.count("role:button[Copy as text]")).toBe(2);
    const region = "role:region[80 rows · 3 columns]";
    const box = app.layout(region)!;
    const download = app.layout("id:table-full-download")!;
    expect(Math.abs(box.x + box.width - download.x - download.width)).toBeLessThanOrEqual(8);
    const heading = app.layout("id:table-full-heading")!;
    const row = "id:table-full-row-0";
    const before = app.layout(row)!.y;
    if (!(await isHeadless())) {
      await app.keyboard.press("down");
      await app.waitUntil(() => app.layout(row)!.y < before);
    }
    await app.scroll(region, 600);
    expect(Math.abs(app.layout("id:table-full-heading")!.y - heading.y)).toBeLessThanOrEqual(1);
    expect(app.layout(row)!.y + app.layout(row)!.height).toBeLessThan(heading.y);
    if (!(await isHeadless())) await app.screenshot(`out/table-full-${colorScheme}.png`);
    await app.keyboard.press("escape");
    await app.waitUntil(() => app.count("role:dialog") === 0);
    await app.wait(200);
    await app.keyboard.press("enter");
    await app.waitFor("role:dialog[Deploys by region]");
  });
