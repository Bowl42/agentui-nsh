// Source PickedInViewAcrossViews checks complete selected-row bounds, including a freshly laid-out grid.
import { test, open, expect } from "nsh/test";
test("FilesViewer PickedInViewAcrossViews: a distant selected file remains visible across all modes", async () => {
  using app = await open("./fixtures/files-reveal.tsx", { width: 900, height: 700, platform: "macos" });
  for (const mode of ["List", "Grid", "List", "Columns", "Gallery", "Grid"]) {
    await app.press(`role:button[${mode}]`);
    const selector =
      mode === "List"
        ? "role:treeitem[file-480.txt]"
        : mode === "Columns"
          ? "id:file-column:file-480"
          : "id:file-tile:file-480";
    const viewport = mode === "List" ? "role:tree[acme]" : "role:listbox[acme]";
    await app.waitUntil(() => {
      const row = app.layout(selector),
        view = app.layout(viewport);
      return (
        !!row &&
        !!view &&
        row.x >= view.x - 1 &&
        row.x + row.width <= view.x + view.width + 1 &&
        row.y >= view.y - 1 &&
        row.y + row.height <= view.y + view.height + 1
      );
    });
    const row = app.layout(selector)!;
    expect(!!row).toBe(true);
    const view = app.layout(viewport)!;
    expect(row.x >= view.x - 1 && row.x + row.width <= view.x + view.width + 1).toBe(true);
    expect(row.y >= view.y - 1 && row.y + row.height <= view.y + view.height + 1).toBe(true);
  }
});
