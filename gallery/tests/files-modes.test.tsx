// Grid/gallery stories retain selection, skip disabled tiles and keep resizing exclusive to columns.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/files-modes.tsx";
const options = { width: 900, height: 700, platform: "macos" as const };
test("FilesViewer Grid and DisabledTiles: spatial focus skips disabled files and opens the selected file", async () => {
  using app = await open(fixture, options);
  expect(app.texts().join(" ")).toContain("300 B");
  await app.press("id:file-tile:hero");
  await app.keyboard.press("right");
  expect(app.accessibility("id:selection")!.name).toBe("second");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:opened")!.name).toBe("second");
  await app.press("role:button[List]");
  expect(app.count("role:tree[assets]")).toBe(1);
  await app.press("role:button[Grid]");
  await app.press("id:file-tile:second");
  await app.keyboard.press("left");
  expect(app.accessibility("id:selection")!.name).toBe("hero");
  await app.press("role:button[Gallery]");
  await app.press("id:file-tile:hero");
  await app.keyboard.press("right");
  expect(app.accessibility("id:selection")!.name).toBe("second");
  await app.keyboard.press("left");
  expect(app.accessibility("id:selection")!.name).toBe("hero");
});
test("FilesViewer Gallery: caller preview gives way to file facts and Enter opens", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Gallery]");
  expect(app.count("id:caller-preview")).toBe(1);
  await app.press("id:file-tile:spec");
  expect(app.count("id:caller-preview")).toBe(0);
  expect(app.texts()).toContain("12 pages");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:opened")!.name).toBe("spec");
});
test("FilesViewer NoResizeOutsideColumns: list grid and gallery have no resize separators", async () => {
  using app = await open(fixture, options);
  for (const mode of ["List", "Grid", "Gallery"]) {
    await app.press(`role:button[${mode}]`);
    expect(app.count("role:separator")).toBe(0);
  }
});

test("FilesViewer GalleryInAFolder: nested selection shows siblings and Back selects each parent", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Nested file]");
  await app.press("role:button[Gallery]");
  expect(app.count("role:listbox[lib]")).toBe(1);
  expect(app.texts()).toContain("assets / src / lib");
  await app.press("role:button[Back to src]");
  expect(app.count("role:listbox[src]")).toBe(1);
  expect(app.accessibility("id:selection")!.name).toBe("lib");
  await app.press("role:button[Back to assets]");
  expect(app.count("role:listbox[assets]")).toBe(1);
  expect(app.count("id:files-gallery-path")).toBe(0);
  expect(app.accessibility("id:selection")!.name).toBe("src");
});
