// Automatic renderer thresholds retain the same source and outer scroll viewport.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
for (const count of [500, 501])
  for (const renderer of ["auto", "native", "chunks"])
    test(`code ${renderer} at ${count} lines retains complete source copying`, async () => {
      using app = await open("./fixtures/code-auto.tsx", {
        width: 700,
        height: 600,
        storage: { count: String(count), renderer },
      });
      expect(app.count("id:code:chunks")).toBe(renderer === "chunks" || (renderer === "auto" && count > 500) ? 1 : 0);
      await app.press("Copy");
      expect(app.clipboard()!.split("\n").length).toBe(count);
      expect(app.clipboard()!.startsWith("const line0")).toBe(true);
    });
for (const wrap of [false, true])
  test(`streaming past five hundred keeps the existing scroll offset with wrap ${wrap}`, async () => {
    using app = await open("./fixtures/code-auto.tsx", {
      width: 700,
      height: 600,
      storage: { count: "500", wrap: String(wrap) },
    });
    await app.waitFor("id:code:scroll");
    await app.scroll("id:code:scroll", 1000);
    const before = app.layout("id:code:code")!.y;
    await app.press("Append line");
    expect(app.count("id:code:chunks")).toBe(1);
    const after = app.layout("id:code:chunks")!.y;
    expect(Math.abs(after - before)).toBeLessThan(1);
  });
for (const count of [500, 501])
  test(`wrapped code at ${count} keeps gutters aligned and in the viewport`, async () => {
    using app = await open("./fixtures/code-auto.tsx", {
      width: 700,
      height: 600,
      storage: { count: String(count), wrap: "true" },
    });
    const row = app.layout(count === 500 ? "id:code:number-2" : "id:code:chunks:row-2")!;
    expect(row.height).toBeGreaterThan(20);
    expect(app.layout("id:code:scroll")!.width).toBeLessThan(700);
  });
for (const count of [500, 501])
  test(`select all and keyboard copy include all ${count} source lines`, async () => {
    if (await isHeadless()) return;
    using app = await open("./fixtures/code-auto.tsx", { width: 700, height: 600, storage: { count: String(count) } });
    await app.press("Focus code");
    await app.keyboard.press("mod+a");
    await app.keyboard.press("mod+c");
    expect(app.clipboard()!.split("\n").length).toBe(count);
  });
