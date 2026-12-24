// Navigate: retained tree disclosure and selection, history, modifier-click opening and deduplication.
import { test, open, expect } from "nsh/test";
test("Browser Navigate: file history retains tree state and modifier clicks open an adjacent tab", async () => {
  using app = await open("./fixtures/browser-navigate.tsx", { platform: "macos", width: 900, height: 700 });
  expect(app.count("role:button[Back]")).toBe(0);
  expect(app.count("role:button[Forward]")).toBe(0);
  await app.press("role:treeitem[src]");
  await app.keyboard.press("right");
  await app.press("role:treeitem[deploy.ts]");
  await app.keyboard.press("enter");
  expect(app.count("role:region[deploy.ts]") > 0).toBe(true);
  await app.press("role:button[Back]");
  expect(app.accessibility("role:treeitem[src]")!.expanded).toBe(true);
  expect(app.accessibility("role:treeitem[deploy.ts]")!.selected).toBe(true);
  await app.press("role:treeitem[src]");
  await app.keyboard.press("left");
  await app.press("role:button[Forward]");
  await app.press("role:button[Back]");
  expect(app.accessibility("role:treeitem[src]")!.expanded).toBe(false);
  await app.press("role:treeitem[package.json]");
  await app.keyboard.press("enter");
  expect(app.count("role:tab")).toBe(2);
  expect(app.accessibility("role:tab[package.json]")!.selected).toBe(true);
  await app.press("role:button[Back]");
  await app.press("role:button[Forward]");
  expect(app.accessibility("role:tab[package.json]")!.selected).toBe(true);
  await app.press("role:button[Back]");
  try {
    await app.keyboard.down("ctrl");
  } catch (error) {
    if (!String(error).includes("holding keys runs headless")) throw error;
    // macOS nsh/test cannot hold a modifier during a native pointer press.
    await app.press("role:button[Open the preview]");
    expect(app.count("role:tab")).toBe(2);
    expect(app.accessibility("role:tab[Browser]")!.selected).toBe(true);
    return;
  }
  await app.press("id:file-row:package.json");
  await app.keyboard.up("ctrl");
  expect(app.count("role:tab")).toBe(3);
  expect(app.accessibility("role:tab[package.json]")!.selected).toBe(true);
  const files = app.layout("role:tab[Files]")!,
    code = app.layout("role:tab[package.json]")!,
    web = app.layout("role:tab[Browser]")!;
  expect(code.x > files.x && code.x < web.x).toBe(true);
  await app.press("role:button[Open the preview]");
  expect(app.count("role:tab")).toBe(3);
  expect(app.accessibility("role:tab[Browser]")!.selected).toBe(true);
});
