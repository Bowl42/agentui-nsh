// Remaining long-code stories cover bounded materialization and scroll-edge affordances.
import { expect, open, test } from "nsh/test";
const fixture = "./fixtures/code-rest.tsx";
test("FoldLong keeps five thousand lines copyable while materializing only the viewport", async () => {
  using app = await open(fixture, { platform: "macos", width: 700, height: 600 });
  expect(app.count("id:long:chunks")).toBe(0);
  const folded = app.layout("id:long:code")!;
  expect(folded.height).toBe(256);
  await app.press("Copy");
  expect(app.clipboard()!.endsWith("[5000] compiled module 5000")).toBe(true);
  await app.press("Show all 5000 lines");
  expect(app.count("id:long:chunks:chunk-0")).toBe(1);
  expect(app.layout("id:long:chunks:code-0")!.x).toBe(folded.x);
  expect(app.count("id:long:chunks:chunk-4992")).toBe(0);
  await app.scroll("id:long:scroll", 2000);
  expect(app.accessibility("role:button[Show less 5000 lines]")!.expanded).toBe(true);
  await app.press("Collapse");
  expect(app.layout("id:long:code")!.height).toBe(folded.height);
});
test("FoldLongStreaming appends beyond five hundred without materializing folded rest", async () => {
  using app = await open(fixture, { platform: "macos", width: 700, height: 600 });
  await app.press("Streaming");
  const before = app.layout("id:long:code")!;
  await app.press("Append");
  expect(app.count("role:button[Show all 501 lines]")).toBe(1);
  expect(app.count("id:long:chunks")).toBe(0);
  expect(app.layout("id:long:code")!.height).toBe(before.height);
  await app.press("Copy");
  expect(app.clipboard()!.split("\n").length).toBe(501);
  expect(app.clipboard()!.endsWith("[501] compiled module 501")).toBe(true);
});
test("Height scroll fades follow both owned axes without fading the header", async () => {
  using app = await open(fixture, { platform: "macos", width: 700, height: 600 });
  await app.press("Edges");
  await app.press("Show all 30 lines");
  const header = app.layout("id:edges:header")!;
  expect(app.viewStyle("id:edges:scroll:fade-start")!.opacity).toBe(0);
  await app.waitUntil(() => app.viewStyle("id:edges:scroll:fade-end")!.opacity === 1);
  await app.scroll("id:edges:scroll", 100);
  expect(app.viewStyle("id:edges:scroll:fade-start")!.opacity).toBe(1);
  expect(app.viewStyle("id:edges:scroll:fade-end")!.opacity).toBe(1);
  await app.scroll("id:edges:horizontal", 100);
  await app.waitUntil(() => app.viewStyle("id:edges:horizontal:fade-start")!.opacity === 1);
  expect(app.layout("id:edges:header")!.y).toBe(header.y);
  await app.scroll("id:edges:scroll", 10000);
  expect(app.viewStyle("id:edges:scroll:fade-end")!.opacity).toBe(0);
});

test("Fold retains the twelve-line preview and sideways fades while toggling full source", async () => {
  using app = await open(fixture, { platform: "macos", width: 700, height: 850 });
  await app.press("Fold");
  expect(app.layout("id:edges:content")!.height).toBe(248);
  const footer = app.layout("role:button[Show all 30 lines]")!;
  expect(footer.height).toBe(36);
  expect(footer.width).toBe(app.layout("id:edges")!.width - 2);
  await app.scroll("id:edges:horizontal", 100);
  await app.waitUntil(() => app.viewStyle("id:edges:horizontal:fade-start")!.opacity === 1);
  await app.press("Copy");
  expect(app.clipboard()!.split("\n").length).toBe(30);
  await app.press("Show all 30 lines");
  expect(app.layout("id:edges:content")!.height).toBeGreaterThan(248);
  await app.press("Collapse");
  expect(app.layout("id:edges:content")!.height).toBe(248);
});
