// Folder source plays cover default columns, caller places, creation failures and accessible resizing.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/folder-columns.tsx",
  options = { width: 1100, height: 850, platform: "macos" as const };
test("FolderPicker Default: lazy columns keep Enter separate from Choose and Cancel", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Choose folder]");
  expect(app.accessibility("role:button[Columns]")!.pressed).toBe("true");
  expect(app.texts()).toContain("4 items");
  expect(app.count("role:option[readme.txt]")).toBe(0);
  await app.press("role:option[code]");
  await app.press("role:option[samples]");
  expect(app.texts()).toContain("Loading…");
  // The caller completes its request independently of the modal.
  await app.press("role:button[Cancel]");
  await app.press("role:button[Finish loading]");
  await app.press("role:button[Choose folder]");
  await app.press("role:option[code]");
  await app.press("role:option[samples]");
  await app.waitFor("role:option[examples]");
  await app.press("role:option[examples]");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:calls")!.name).toBe("0");
  expect(app.value("id:folder-path")).toBe("~/code/samples/examples");
  await app.press("role:button[Choose]");
  expect(app.accessibility("id:chosen")!.name).toBe("~/code/samples/examples");
  await app.press("role:button[Choose folder]");
  await app.press("role:button[Cancel]");
  expect(app.accessibility("id:calls")!.name).toBe("1");
  await app.press("role:button[Choose folder]");
  await app.type("id:folder-path", "");
  await app.keyboard.press("mod+enter");
  expect(app.accessibility("id:calls")!.name).toBe("2");
});
test("FolderPicker Places: caller current place changes root and clears the path", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Choose folder]");
  expect(app.accessibility("role:button[Home]")!.selected).toBe(true);
  // One column keeps a column's width.
  expect(app.layout("role:listbox[~]")!.width).toBeLessThan(300);
  await app.press("role:button[Recent]");
  expect(app.accessibility("role:button[Recent]")!.selected).toBe(true);
  // agentui: the path field shows the place's folder by `pathOf`, its id by default; its own
  // story's empty field comes from an app's `pathOf` giving none for a list such as Recent.
  expect(app.value("id:folder-path")).toBe("recent");
  // agentui (`src/components/files-viewer.tsx:1972`, af666c4): an empty root column returns
  // `empty` (`files-viewer-empty`) instead of a column listbox.
  expect(app.count("id:files-viewer-empty")).toBe(1);
  expect(app.texts()).toContain("No folders");
  expect(app.count("role:option[code]")).toBe(0);
});
test("FolderPicker NewFolder: create updates caller data and collision errors preserve the draft", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Choose folder]");
  await app.press("role:button[New folder]");
  await app.type("id:folder-create-name", "workspace");
  await app.keyboard.press("enter");
  await app.waitFor("role:option[workspace]");
  expect(app.count("id:folder-create-name")).toBe(0);
  await app.press("role:option[workspace]");
  expect(app.value("id:folder-path")).toBe("~/workspace");
  await app.press("role:button[New folder]");
  await app.type("id:folder-create-name", "exists");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("A folder with that name already exists");
  await app.keyboard.press("escape");
  expect(app.count("id:folder-create-name")).toBe(0);
  expect(app.count("role:dialog[Choose a folder]")).toBe(1);
  await app.keyboard.press("enter");
  expect(app.count("id:folder-create-name")).toBe(1);
});
test("FolderPicker ColumnsResize: keyboard changes the real column width", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Choose folder]");
  await app.press("role:option[code]");
  await app.press("role:adjustable[Resize ~ column]");
  await app.keyboard.press("right");
  expect(Math.round(app.layout("role:listbox[~]")!.width)).toBe(192);
  await app.keyboard.press("end");
  // agentui's End widens a column to the most the other shown columns leave it (`widestFor`),
  // 480 only where there is room: beside the places, the two columns fill the browser.
  // agentui (`src/components/files-viewer.tsx:1884-1892,2031`, af666c4): the column resize handle
  // overlays the 1px border (`-ms-px w-px`), taking no horizontal room, so `widestFor(0)` is
  // `browser.width - next.width`.
  const browser = app.layout("id:folder-viewer")!,
    next = app.layout("role:listbox[code]")!;
  expect(Math.round(app.layout("role:listbox[~]")!.width)).toBe(browser.width - next.width);
  expect(app.layout("role:listbox[~]")!.width).toBeLessThan(480);
});
