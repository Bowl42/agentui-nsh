// Measures the supported portions of the source typography, list and table stories.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
const start = () => open("./fixtures/markdown-prose-layout.tsx", { platform: "macos", width: 900, height: 1000 });
test("Type preserves CJK prose metrics and smaller inline code", async () => {
  using app = await start();
  await app.press("role:button[type]");
  await app.waitFor("text:デプロイが遅くなった理由");
  expect(app.spanStyle("text:デプロイが遅くなった理由").fontSize).toBe(18);
  const body = app.spanStyle("text:" + app.texts().find((t) => t.startsWith("キャッシュは")));
  expect(body.fontSize).toBe(16);
  expect(body.lineHeight).toBe(28);
  expect(
    app.spanStyle("text:" + app.texts().find((t) => t.startsWith("キャッシュは")) + " >> text:contentHash").fontSize,
  ).toBe(13);
});
test("Spacing preserves heading list quote table and rule gaps", async () => {
  using app = await start();
  const box = (text: string) => app.layout("text:" + text)!;
  const gap = (a: string, b: string) => box(b).y - box(a).y - box(a).height;
  expect(box("Title").y).toBe(app.layout("id:prose")!.y);
  expect(gap("Title", "A paragraph first.")).toBe(8);
  expect(gap("A paragraph first.", "Section")).toBe(24);
  expect(gap("Section", "Sub section")).toBe(24);
  expect(gap("Sub section", "Text under it.")).toBe(8);
  expect(gap("Text under it.", "one")).toBe(12);
  expect(gap("two", "A quote")).toBe(12);
  // The table action row has a centered sixteen-point label within its 28pt height.
  expect(gap("A quote", "1 row · 2 columns") - 6).toBe(12);
  // Last cell: 8pt bottom padding + 1pt border, then 24pt, 1pt rule, 24pt.
  expect(gap("2", "Small heading")).toBe(58);
  expect(gap("Small heading", "Right after it.")).toBe(8);
  const end = box("Right after it."),
    root = app.layout("id:prose")!;
  expect(end.y + end.height).toBe(root.y + root.height);
});
test("ListFrom98 preserves numbering and aligns all item text", async () => {
  using app = await start();
  await app.press("role:button[list]");
  await app.waitFor("text:101.");
  const x = app.layout("text:charlie")!.x;
  for (const name of ["alpha", "bravo", "delta"]) expect(app.layout("text:" + name + " >> nth=0")!.x).toBe(x);
  for (const marker of ["98.", "99.", "100.", "101."]) expect(app.layout("text:" + marker)!.height).toBe(28);
});
test("BulletsCentred aligns nested and wrapped markers to the first prose line", async () => {
  using app = await start();
  await app.press("role:button[bullets]");
  await app.waitFor("text:First item");
  for (const [marker, text] of [
    ["text:• >> nth=0", "First item"],
    ["text:• >> nth=1", "Another item"],
    ["text:◦", "Nested item"],
    ["text:• >> nth=2", "Last item"],
  ]) {
    const dot = app.layout(marker)!,
      line = app.layout("text:" + app.texts().find((t) => t.startsWith(text)))!;
    expect(dot.y + dot.height / 2).toBe(
      line.y + app.spanStyle("text:" + app.texts().find((t) => t.startsWith(text))).lineHeight! / 2,
    );
  }
  expect(app.layout("text:" + app.texts().find((t) => t.startsWith("Another item")))!.height).toBeGreaterThan(28);
});
test("BulletsCentred also aligns compact twenty-point prose", async () => {
  using app = await start();
  await app.press("role:button[compact]");
  await app.waitFor("text:First compact item");
  for (const [marker, text] of [
    ["text:• >> nth=0", "First compact item"],
    ["text:◦", "Nested compact item"],
    ["text:• >> nth=2", "Last compact item"],
  ]) {
    const dot = app.layout(marker)!,
      line = app.layout("text:" + text)!;
    expect(app.spanStyle("text:" + text).fontSize).toBe(13);
    expect(app.spanStyle("text:" + text).lineHeight).toBe(20);
    expect(dot.y + dot.height / 2).toBe(line.y + 10);
  }
  if (!(await isHeadless())) {
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/markdown-compact-${scheme}.png`);
    }
  }
});
for (const colorScheme of ["light", "dark"] as const)
  test("WideTable wraps long cells and TableSpreadNoRoom stays in its lane " + colorScheme, async () => {
    using app = await start();
    await app.setColorScheme(colorScheme);
    await app.press("role:button[wide]");
    await app.waitFor("text:Sentence");
    const selector = (prefix: string) => "text:" + app.texts().find((t) => t.startsWith(prefix));
    const sentence = selector("A sentence with several ordinary words");
    for (const cell of [sentence, selector("acme/packages/"), "text:Documentation", selector("0123456789abcdef")])
      expect(app.layout(cell)!.width).toBeLessThanOrEqual(480);
    expect(app.layout(sentence)!.height).toBeGreaterThan(app.spanStyle(sentence).lineHeight!);
    expect(app.layout("text:Documentation")!.height).toBe(app.spanStyle("text:Documentation").lineHeight);
    expect(app.layout("id:prose")!.width).toBe(app.layout("id:lane")!.width);
    expect(app.layout("text:Sentence")!.x).toBe(app.layout("id:lane")!.x);
    const x = app.layout(sentence)!.x;
    await app.scroll(sentence, 200);
    expect(app.layout(sentence)!.x).toBeLessThan(x);
    if (!(await isHeadless())) await app.screenshot(`out/markdown-prose-${colorScheme}.png`);
  });

test("TableStreaming keeps completed rows and a stable constrained lane", async () => {
  using app = await start();
  await app.press("role:button[stream]");
  await app.waitFor("text:Compare them.");
  expect(app.texts().join("\n")).not.toContain("|");
  await app.press("role:button[Next chunk]");
  await app.waitFor("text:Basic");
  expect(app.texts()).not.toContain("Dedicated");
  const width = app.layout("id:prose")!.width;
  const first = app.layout("text:Basic")!;
  await app.press("role:button[Next chunk]");
  await app.waitFor("text:Dedicated");
  expect(app.layout("id:prose")!.width).toBe(width);
  expect(app.layout("text:Basic")!.y).toBe(first.y);
  expect(app.count("text:Basic")).toBe(1);
});
