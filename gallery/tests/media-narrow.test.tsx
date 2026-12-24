// Phone media tools retain their size below the filename, using the shared viewer frame.
// agentui's ToolbarNarrow story wraps with its own tools (path, back, add to chat, download,
// More): the fixture is that story's, since the media-images fixture's fewer tools leave its
// name whole on one row in agentui too.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("MediaViewer ToolbarNarrow: the filename has its own row above full-height tools", async () => {
  using app = await open("./fixtures/media-narrow.tsx", { platform: "ios", width: 390, height: 700 });
  const bar = app.layout("id:viewer-toolbar")!;
  const path = app.layout("id:viewer-path-group")!;
  const tools = app.layout("id:viewer-tools-group")!;
  const actions = app.layout("id:viewer-actions-group")!;
  expect(path.width).toBeGreaterThan(48);
  expect(path.y + path.height <= actions.y).toBe(true);
  expect(actions.height).toBe(36);
  expect(tools.hidden || tools.height === 36).toBe(true);
  expect(actions.x >= 0 && actions.x + actions.width <= 390).toBe(true);
  expect(bar.height).toBeGreaterThan(44);
  expect(app.texts()).toContain("hero");
  // Its name whole, not cut: its folders back beside it on the row of its own.
  expect(app.layout("text:hero")!.clipped).toBe(false);
  expect(app.layout("text:.png")!.clipped).toBe(false);
  expect(app.texts()).toContain("assets");
});
test("MediaViewer ToolbarNarrow: one row again where it is wide", async () => {
  using app = await open("./fixtures/media-narrow.tsx", { width: 900, height: 700 });
  const bar = app.layout("id:viewer-toolbar")!;
  const path = app.layout("id:viewer-path-group")!;
  const actions = app.layout("id:viewer-actions-group")!;
  expect(bar.height).toBe(44);
  expect(path.y).toBe(actions.y);
});
