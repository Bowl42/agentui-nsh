// Number, offset and long-gutter source stories preserve line correspondence and copy semantics.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/code-numbers.tsx";
test("code line numbers correspond to source lines but stay out of copying", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.texts()).toContain("1\n2\n3");
  expect(app.layout("id:normal:numbers")!.height).toBe(app.layout("id:normal:code")!.height);
  await app.press("id:normal >> role:button[Copy]");
  expect(app.clipboard()).toBe("one\ntwo\nthree");
});
test("code starting line offsets the gutter without changing source", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.texts()).toContain("42\n43\n44");
  await app.press("id:offset >> role:button[Copy]");
  expect(app.clipboard()).toBe("one\ntwo\nthree");
});
for (const colorScheme of ["light", "dark"] as const)
  test(`long code line numbers reserve the widest gutter in ${colorScheme}`, async () => {
    const app = await open(fixture, { platform: "macos", colorScheme });
    expect(app.texts().filter((t) => t === "9998\n9999\n10000").length).toBe(2);
    expect(app.layout("id:long:numbers")!.width).toBeGreaterThan(app.layout("id:normal:numbers")!.width);
    for (const id of ["long", "small"]) {
      const gutter = app.layout(`id:${id}:numbers`)!,
        code = app.layout(`id:${id}:code`)!;
      expect(code.x).toBe(gutter.x + gutter.width);
      expect(code.y).toBe(gutter.y);
      expect(code.height).toBe(gutter.height);
    }
    try {
      await app.screenshot(`out/code-numbers-${colorScheme}.png`);
    } catch (e) {
      if (!String(e).includes("a screenshot needs a real platform")) throw e;
    }
  });
