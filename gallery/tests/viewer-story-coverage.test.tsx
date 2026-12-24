// Direct story assertions for supported viewer states; unported plays stay pending in parity.
import { test, open, expect } from "nsh/test";
test("Viewer Unsupported: title and explanation remain visible", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:viewer");
  expect(app.shows("text:No preview")).toBe(true);
  expect(app.shows("text:This file cannot be shown here.")).toBe(true);
});
test("Viewer NoEdits: no edit toolbar is exposed", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:viewer");
  expect(app.count("role:toolbar[Edit]")).toBe(0);
});
test("CodeViewer NotJson: source code has no JSON formatting action", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:code-viewer");
  expect(app.count("role:button[Format JSON]")).toBe(0);
});
test("VirtualList ScrollToKey: reveal a recycled item and report a missing key", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:virtual-list");
  await app.press("role:button[Go to item 5000]");
  await app.wait(200);
  expect(app.shows("text:Item 5000")).toBe(true);
  const item = app.layout("text:Item 5000")!;
  const list = app.layout("id:virtual-items")!;
  expect(item.y >= list.y && item.y + item.height <= list.y + list.height + 1).toBe(true);
  await app.press("role:button[Go to missing item]");
  expect(app.shows("text:No such item.")).toBe(true);
});
