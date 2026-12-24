// Verifies aligned clipboard formats, table header placement, folded code and bounded prose.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
const start = () => open("./fixtures/markdown-blocks.tsx", { platform: "macos", width: 900, height: 1000 });
test("TableHeader keeps row count and both actions above the first table row", async () => {
  using app = await start();
  const header = app.layout("text:3 rows · 3 columns")!;
  const table = app.layout("text:Chunk")!;
  expect(header.y + header.height).toBeLessThanOrEqual(table.y);
  for (const name of ["Copy table", "Full screen"]) {
    const action = app.layout("role:button[" + name + "]")!;
    expect(action.y + action.height).toBeLessThanOrEqual(table.y);
  }
});
test("TableCopy preserves aligned Markdown and HTML together", async () => {
  using app = await start();
  await app.press("role:button[Copy table]");
  await app.waitFor("role:button[Copied]");
  const expected =
    "| Chunk | Before | After |\n| :--- | ---: | ---: |\n| acme.js | 412 KB | 96 KB |\n| vendor.js | — | 141 KB |\n| pricing.css | 38 KB | 6 KB |";
  expect(app.clipboard()).toBe(expected);
  if (await isHeadless()) {
    const item = app.clipboardItem()!;
    expect(item.text).toBe(expected);
    expect((item.html!.match(/<th>/g) ?? []).length).toBe(3);
    expect((item.html!.match(/<tr>/g) ?? []).length).toBe(4);
  }
});
test("LongCode reads fence title copies all lines expands collapses and opens source", async () => {
  using app = await start();
  await app.press("role:button[long]");
  expect(app.texts()).toContain("scripts/build.ts");
  expect(
    app
      .texts()
      .find((t) => t.startsWith("const step1"))!
      .split("\n").length,
  ).toBe(12);
  expect(app.texts().join("\n")).not.toContain("const step40");
  await app.press("role:button[Copy]");
  expect(app.clipboard()).toContain("const step40 = await run(40)");
  await app.press("role:button[Show all 40 lines]");
  expect(app.texts().join("\n")).toContain("const step40 = await run(40)");
  expect(app.accessibility("role:button[Show less 40 lines]")!.expanded).toBe(true);
  await app.press("role:button[Collapse]");
  expect(app.texts().join("\n")).not.toContain("const step40");
  await app.press("role:button[Open]");
  const value = JSON.parse(app.texts().find((t) => t.startsWith('{"code":'))!);
  expect(value.title).toBe("scripts/build.ts");
  expect(value.language).toBe("ts");
  expect(value.code.split("\n").length).toBe(40);
});
test("LongPath wraps within a narrow conversation", async () => {
  using app = await start();
  await app.press("role:button[path]");
  const root = app.layout("id:path")!;
  const text = app.layout("text:" + app.texts().find((t) => t.startsWith("acme/app/packages"))!)!;
  expect(root.width).toBeLessThanOrEqual(288);
  expect(text.width).toBeLessThanOrEqual(root.width);
  expect(text.height).toBeGreaterThan(28);
});
test("PhoneLines uses sixteen-point text on twenty-eight-point lines at narrow width", async () => {
  using app = await start();
  await app.press("role:button[phone]");
  for (const text of ["A paragraph.", "Detail", "first item", "second item"]) {
    const style = app.spanStyle("text:" + text);
    expect(style.fontSize).toBe(16);
    expect(style.lineHeight).toBe(28);
  }
});
test("FinishedNoFade starts completed paragraphs fully opaque", async () => {
  using app = await start();
  await app.press("role:button[finished]");
  for (const text of ["Acme checks passed.", "The release is ready."])
    expect(app.viewStyle("text:" + text)!.effectiveOpacity).toBe(1);
});

test("WrappingInlineCode keeps the code treatment across wrapped lines", async () => {
  using app = await start();
  await app.press("role:button[inline]");
  const code = "acme/packages/cache/".repeat(12);
  const style = app.spanStyle("text:" + code);
  expect(style.fontFamily).toContain("monospace");
  expect(style.backgroundColor).toBeTruthy();
  expect(style.fontSize).toBe(13);
  const box = app.layout("text:Use " + code + " here.")!;
  expect(box.height).toBeGreaterThan(28);
  expect(app.layout("id:inline-code")!.width).toBeLessThanOrEqual(288);
});
