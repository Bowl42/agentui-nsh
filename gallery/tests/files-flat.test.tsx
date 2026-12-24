// Source flat list play verifies asynchronous entry and keyboard return to the folder left behind.
import { test, open, expect } from "nsh/test";
test("FilesViewer FlatList: click opens loading data and Left Backspace and Enter preserve focus", async () => {
  using app = await open("./fixtures/files-flat.tsx", { width: 900, height: 700, platform: "macos" });
  expect(app.count("role:listbox[Home]")).toBe(1);
  await app.press("role:option[folder]");
  expect(app.texts()).toContain("Loading…");
  await app.press("role:button[Finish loading]");
  // Move the keyboard into the child without triggering open-on-click again.
  await app.keyboard.press("tab");
  await app.press("role:option[child]");
  await app.keyboard.press("left");
  expect(app.accessibility("id:selected")!.name).toBe("folder");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:opened")!.name).toBe("folder");
  await app.keyboard.press("backspace");
  expect(app.accessibility("id:selected")!.name).toBe("folder");
});
