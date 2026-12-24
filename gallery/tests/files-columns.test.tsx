// Source column plays: cascading navigation, loading, preview history, virtual End/Home and app-owned resizing.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/files-columns.tsx";
const options = { width: 900, height: 700, platform: "macos" as const };
test("FilesViewer Columns: folder keys reveal loading and fold ancestors beside the preview", async () => {
  // At agentui's story width (its Panel, 600 points): agentui folds the first columns only
  // when they and the preview do not fit, and at 900 all three fit beside it (the TSX
  // library folded them at any width).
  using app = await open(fixture, { ...options, width: 600 });
  await app.press("id:file-column:src");
  expect(app.count("role:listbox[src]")).toBe(1);
  await app.keyboard.press("right");
  expect(app.texts()).toContain("Loading…");
  expect(app.accessibility("id:expanded")!.name).toBe("components");
  await app.keyboard.press("down");
  await app.keyboard.press("right");
  expect(app.count("id:files-preview")).toBe(1);
  expect(app.count("role:listbox[acme]")).toBe(0);
  await app.press("role:button[Back to src]");
  expect(app.count("role:listbox[src]")).toBe(1);
  expect(app.count("id:files-preview")).toBe(0);
  await app.press("role:button[Forward to lib]");
  await app.press("id:file-column:code");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:opened")!.name).toBe("code");
  await app.keyboard.press("left");
  expect(app.accessibility("id:selected")!.name).toBe("lib");
});
test("FilesViewer LongColumn: End and Home recycle distant folders and keep keyboard focus", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Many]");
  expect(app.count("role:option")).toBeLessThan(100);
  await app.press("id:file-column:folder-0");
  await app.keyboard.press("end");
  expect(app.accessibility("id:selected")!.name).toBe("folder-499");
  await app.keyboard.press("home");
  expect(app.accessibility("id:selected")!.name).toBe("folder-0");
});
test("FilesViewer ColumnWidthsControlled: keyboard requests a width without changing caller-owned geometry", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Controlled]");
  const handle = "role:adjustable[Resize acme column]";
  expect(Math.round(app.layout("role:listbox[acme]")!.width)).toBe(240);
  await app.press(handle);
  await app.keyboard.press("right");
  expect(app.accessibility("id:requested")!.name).toBe('{"0":256}');
  expect(Math.round(app.layout("role:listbox[acme]")!.width)).toBe(240);
});

test("FilesViewer ColumnsResize: keyboard steps bounds reset and selection remain independent", async () => {
  using app = await open(fixture, { ...options, width: 700 });
  const handle = "role:adjustable[Resize acme column]";
  await app.press(handle);
  const size = () => Math.round(app.layout("role:listbox[acme]")!.width);
  await app.keyboard.press("right");
  expect(size()).toBe(192);
  await app.keyboard.press("left");
  expect(size()).toBe(176);
  await app.keyboard.press("shift+right");
  expect(size()).toBe(240);
  await app.keyboard.press("home");
  expect(size()).toBe(160);
  await app.keyboard.press("end");
  expect(size()).toBe(480);
  await app.keyboard.press("enter");
  expect(size()).toBe(176);
  expect(app.accessibility("id:selected")?.name ?? "").toBe("");
  await app.press("id:file-column:src");
  await app.press("id:file-column:lib");
  expect(app.count("role:adjustable")).toBe(3);
  await app.press("role:adjustable[Resize lib column]");
  await app.keyboard.press("right");
  await app.keyboard.press("left");
  expect(app.accessibility("id:selected")!.name).toBe("lib");
  await app.press(handle);
  await app.keyboard.press("end");
  expect(size()).toBeLessThan(480);
  expect(app.count("role:listbox[lib]")).toBe(1);
  await app.press(handle);
  await app.press(handle);
  expect(size()).toBe(176);
  await app.press("role:adjustable[Resize src column]");
  await app.keyboard.press("end");
  expect(app.layout("role:listbox[src]")!.width).toBeLessThan(480);
  await app.keyboard.press("left");
  expect(app.count("role:listbox[acme]")).toBe(1);
});

test("FilesViewer OpenFolders: Enter opens a folder while Right keeps native disclosure", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[List]");
  await app.press("role:treeitem[src]");
  await app.keyboard.press("left");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:opened")!.name).toBe("src");
  expect(app.accessibility("role:treeitem[src]")!.expanded).toBe(false);
  await app.keyboard.press("right");
  expect(app.accessibility("role:treeitem[src]")!.expanded).toBe(true);
  await app.press("role:treeitem[lib]");
  await app.press("role:treeitem[lib]");
  expect(app.accessibility("id:opened")!.name).toBe("lib");
  await app.press("role:button[Columns]");
  await app.press("role:option[public]");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:opened")!.name).toBe("public");
});

test("FilesViewer DescriptionGivesWay: description yields width before the filename", async () => {
  using app = await open(fixture, options);
  const name = app.layout("text:acme-app")!,
    description = app.layout("text:Git repository")!;
  await app.press("role:adjustable[Resize acme column]");
  await app.keyboard.press("end");
  const wideName = app.layout("text:acme-app")!,
    wideDescription = app.layout("text:Git repository")!;
  expect(Math.abs(name.width - wideName.width) < 1).toBe(true);
  expect(description.width < wideDescription.width).toBe(true);
  expect(name.x + name.width <= description.x + 1).toBe(true);
});
