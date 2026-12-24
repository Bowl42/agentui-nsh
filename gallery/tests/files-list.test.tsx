// Source List play: nested status, recursive counts, Enter and parent disclosure navigation.
import { test, open, expect } from "nsh/test";
test("FilesViewer List: nested selection counts changes and traverses parent disclosure", async () => {
  using app = await open("./fixtures/files-list.tsx", { platform: "macos", width: 1000, height: 700 });
  expect(app.accessibility("role:treeitem[debounce.ts]")!.selected).toBe(true);
  expect(app.texts()).toContain("added");
  expect(app.texts()).toContain("13 items · 3 changed");
  expect(app.layout("role:treeitem[.storybook]")!.y < app.layout("role:treeitem[src]")!.y).toBe(true);
  expect(app.layout("role:treeitem[debounce.ts]")!.y > app.layout("role:treeitem[lib]")!.y).toBe(true);
  await app.press("role:treeitem[debounce.ts]");
  await app.keyboard.press("down");
  expect(app.accessibility("role:treeitem[utils.ts]")!.selected).toBe(true);
  await app.keyboard.press("enter");
  expect(app.accessibility("id:opened")!.name).toBe("utils");
  await app.keyboard.press("left");
  expect(app.accessibility("role:treeitem[lib]")!.selected).toBe(true);
  expect(app.accessibility("role:treeitem[lib]")!.expanded).toBe(true);
  await app.keyboard.press("left");
  expect(app.accessibility("role:treeitem[lib]")!.expanded).toBe(false);
  expect(app.count("role:treeitem[utils.ts]")).toBe(0);
  await app.keyboard.press("right");
  expect(app.accessibility("role:treeitem[lib]")!.expanded).toBe(true);
});
