// Folded code stays bounded; explicit source search can reveal an unmounted chunk and copying retains all source.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("chunk code folds twenty thousand lines and copies the complete appended source", async () => {
  using app = await open("./fixtures/code-chunks.tsx", { width: 800, height: 700 });
  expect(app.count("id:code:chunks")).toBe(0);
  expect(app.layout("id:code:content")!.height).toBeLessThan(300);
  await app.press("Append");
  await app.press("Copy");
  expect(app.clipboard()!.split("\n").length).toBe(20001);
  expect(app.clipboard()!.endsWith('const final = "tail";')).toBe(true);
});
test("source search opens and materializes a late chunk without mounting the full document", async () => {
  using app = await open("./fixtures/code-chunks.tsx", { width: 800, height: 700 });
  await app.press("Find late line");
  await app.waitFor("id:code:chunks:chunk-19968");
  expect(app.count("id:code:chunks:chunk-0")).toBe(0);
  expect(app.layout("id:code:scroll")!.height).toBe(360);
  expect(app.layout("id:code:chunks:gutter-19968")!.height).toBe(32 * 20);
});

test("replacing the source invalidates completed chunks", async () => {
  using app = await open("./fixtures/code-chunks.tsx", { width: 800, height: 700 });
  await app.press("Find late line");
  await app.waitFor("id:code:chunks:chunk-19968");
  await app.press("Replace source");
  await app.waitFor("id:code:chunks:chunk-0");
  expect(app.count("id:code:chunks:chunk-19968")).toBe(0);
  await app.press("Copy");
  expect(app.clipboard()).toBe('const replacement = "changed";');
});

for (const colorScheme of ["light", "dark"] as const)
  test(`chunk viewport keeps the header outside scrolling in ${colorScheme}`, async () => {
    using app = await open("./fixtures/code-chunks.tsx", { width: 800, height: 700, colorScheme });
    const before = app.layout("id:code:header")!;
    await app.press("Find late line");
    await app.waitFor("id:code:chunks:chunk-19968");
    expect(app.layout("id:code:header")!.y).toBe(before.y);
    if (!(await isHeadless())) await app.screenshot(`out/code-chunks-${colorScheme}.png`);
  });
