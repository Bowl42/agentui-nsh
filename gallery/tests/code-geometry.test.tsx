// Source editor geometry is checked through the native editor's own measured row bounds.
import { test, open, expect, type App } from "nsh/test";
const fixture = "./fixtures/code-geometry.tsx",
  options = { platform: "macos" as const, width: 900, height: 700 };
const inspect = async (app: App) => {
  const read = () => JSON.parse(app.accessibility("id:geometry")!.name);
  let report = read();
  const previous = report.revision;
  await app.host.send("inspect");
  await app.waitUntil(() => {
    report = read();
    return report.revision > previous;
  });
  return report;
};
test("CodeViewer repeated inspection returns fresh reports with stable row and viewport bounds", async () => {
  using app = await open(fixture, options);
  const frame = app.layout("id:code-editor");
  const first = await inspect(app);
  const second = await inspect(app);
  expect(second.revision).toBe(first.revision + 1);
  expect(first.row5.length).toBe(1);
  expect(second.row5).toEqual(first.row5);
  expect(app.layout("id:code-editor")).toEqual(frame);
});
test("CodeViewer GoToLine: a folded target unfolds selects and clamps to the final line", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Fold first]");
  expect((await inspect(app)).row5).toEqual([]);
  await app.press("role:button[Find]");
  await app.type("id:code-find", ":5");
  expect(app.texts()).toContain("Line 5");
  const found = await inspect(app);
  expect(found.row5.length > 0).toBe(true);
  expect(found.selections[0].head.line).toBe(4);
  await app.type("id:code-find", "");
  await app.keyboard.press("mod+a");
  await app.type("id:code-find", ":999");
  expect(app.texts()).toContain("Line 12");
  expect((await inspect(app)).selections[0].head.line).toBe(11);
});
test("CodeViewer Wrap: callback accompanies removal of horizontal overflow", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Wide line]");
  await app.press("role:button[Scroll right]");
  expect((await inspect(app)).offset.x > 0).toBe(true);
  await app.press("role:button[Wrap lines]");
  expect(app.texts()).toContain("Requested true");
  const wrapped = (await inspect(app)).first;
  const viewport = app.layout("id:code-editor")!;
  expect(wrapped.length > 1).toBe(true);
  for (const part of wrapped) expect(part.pageBounds.size.width <= viewport.width).toBe(true);
});
test("CodeViewer Scrolls: the matched line lies wholly inside the editor viewport", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Long file]");
  await app.press("role:button[Find]");
  await app.type("id:code-find", "needle");
  expect(app.texts()).toContain("1 of 1");
  const found = await inspect(app),
    frame = app.layout("id:code-editor")!;
  expect(found.offset.y > 0).toBe(true);
  expect(found.row151.length).toBe(1);
  const row = found.row151[0].pageBounds;
  expect(row.origin.y >= frame.y).toBe(true);
  expect(row.origin.y + row.size.height <= frame.y + frame.height).toBe(true);
});
test("CodeViewer Embedded: shared toolbar copy find wrap and file facts have no nested code card", async () => {
  using app = await open(fixture, options);
  expect(app.count("id:code-editor")).toBe(1);
  await app.press("role:button[Copy]");
  expect(app.clipboard()).toContain("imageKey");
  await app.press("role:button[Find]");
  await app.type("id:code-find", "image");
  expect(app.texts()).toContain("1 of 5");
  await app.keyboard.press("escape");
  expect(app.count("id:code-find")).toBe(0);
  await app.press("role:button[Wrap lines]");
  expect(app.accessibility("role:button[Wrap lines]")!.pressed).toBe("true");
  // agentui (`src/components/code-viewer.tsx:754-774`, af666c4): `facts` is `[lang, lines, ...details]`;
  // `Line N` is rendered in status `controls` only while find/goto is open (closed by Escape above).
  expect(app.texts()).toContain("TS · 12 lines");
});

test("CodeViewer LineVariants: removed lines are subdued and struck while neighboring lines retain syntax", async () => {
  using app = await open(fixture, options);
  const removed = app.spanStyle("text:  return image.path")!;
  expect(removed.lineThrough).toBe(true);
  expect(app.spanStyle("text:    return hash(image.content)")!.lineThrough).toBe(false);
  expect(app.spanStyle("text:  cache.clear()")!.lineThrough).toBe(false);
  expect(removed.color === app.spanStyle("text:  cache.clear()")!.color).toBe(false);
});
test("CodeViewer Folding: native fold hides its body preserves later numbers and unfolds", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Fold first]");
  const folded = await inspect(app);
  expect(folded.row5.length).toBe(0);
  expect(folded.folds.length).toBe(1);
  expect(app.texts()).toContain("8");
  await app.press("role:button[Unfold first]");
  expect((await inspect(app)).row5.length).toBe(1);
});
