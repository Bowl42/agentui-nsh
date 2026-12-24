// Source Loading verifies the path row height and the remaining loading region.
import { test, open, expect } from "nsh/test";
test("FolderPicker Loading keeps a 28 point path above the loading body", async () => {
  const app = await open("fixtures/folder-loading.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.waitFor("text:Loading…");
  const path = app.layout("id:folder-path")!;
  expect(path.height).toBe(28);
  const status = app.layout("id:folder-viewer")!;
  expect(status.y).toBeGreaterThan(path.y + path.height);
  expect(status.height).toBeGreaterThan(200);
});
