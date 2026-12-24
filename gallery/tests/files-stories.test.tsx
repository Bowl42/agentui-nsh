// File story assertions cover ordering and actual native tree interaction, not internal sort helpers.
import { test, open, expect, type AccessibilityNode, type App } from "nsh/test";
const fixture = "./fixtures/files-stories.tsx";
const flatten = (node: AccessibilityNode | null): AccessibilityNode[] =>
  node ? [node, ...node.children.flatMap(flatten)] : [];
const names = (app: App) =>
  flatten(app.accessibility())
    .filter((node) => node.role === "treeitem")
    .map((node) => node.name)
    .sort((a, b) => app.layout(`role:treeitem[${a}]`)!.y - app.layout(`role:treeitem[${b}]`)!.y);
test("FilesViewer Sort: size order reverses while folders remain first", async () => {
  using app = await open(fixture, { width: 1000, height: 700, platform: "macos" });
  await app.press("role:button[Sort by Size]");
  expect(app.accessibility("role:button[Sort by Size]")?.pressed).toBe("true");
  expect(names(app)).toEqual(["archive", "drafts", "plan.csv", "report.pdf", "notes.md"]);
  await app.press("role:button[Sort by Size]");
  expect(names(app)).toEqual(["archive", "drafts", "notes.md", "plan.csv", "report.pdf"]);
});
test("FilesViewer AppOrder: descriptions and None restore caller order", async () => {
  using app = await open(fixture, { width: 1000, height: 700, platform: "macos" });
  const original = ["notes.md", "report.pdf", "drafts", "plan.csv", "archive"];
  expect(names(app)).toEqual(original);
  expect(app.texts()).toContain("From the app");
  expect(app.accessibility("role:button[Sort by Name]")?.pressed).toBe("false");
  await app.press("role:button[Sort by Name]");
  expect(names(app)).toEqual(["archive", "drafts", "notes.md", "plan.csv", "report.pdf"]);
  // agentui's None is the sort menu's radio item, in the viewer's More menu (the TSX
  // library had a button).
  await app.press("role:button[More]");
  await app.press("role:menuitemradio[None]");
  expect(names(app)).toEqual(original);
});
test("FilesViewer SortTiesByName: equal sizes and dates stay alphabetical in either direction", async () => {
  using app = await open(fixture, { width: 1000, height: 700, platform: "macos" });
  await app.press("role:button[ties]");
  for (const column of ["Size", "Modified"]) {
    await app.press(`role:button[Sort by ${column}]`);
    expect(names(app)).toEqual(["a.txt", "b.txt", "c.txt", "big.bin"]);
    await app.press(`role:button[Sort by ${column}]`);
    expect(names(app)).toEqual(["big.bin", "a.txt", "b.txt", "c.txt"]);
  }
});
test("FilesViewer FoldersOnly: no empty metadata columns or dash placeholders", async () => {
  using app = await open(fixture, { width: 1000, height: 700, platform: "macos" });
  await app.press("role:button[folders]");
  expect(app.count("role:button[Sort by Size]")).toBe(0);
  expect(app.count("role:button[Sort by Modified]")).toBe(0);
  expect(names(app)).toEqual(["acme", "app"]);
  expect(app.texts().join(" ").includes("—")).toBe(false);
});
test("FilesViewer Disabled: pointer and arrow navigation skip disabled folders", async () => {
  using app = await open(fixture, { width: 1000, height: 700, platform: "macos" });
  await app.press("role:button[disabled]");
  expect(app.enabled("role:treeitem[beta]")).toBe(false);
  await expect(app.press("role:treeitem[beta]")).rejects.toThrow();
  expect(app.texts()).toContain("Selected none");
  await app.press("role:treeitem[alpha]");
  await app.keyboard.press("down");
  expect(app.accessibility("role:treeitem[charlie]")?.selected).toBe(true);
  expect(app.texts()).toContain("Selected c");
});
test("FilesViewer Filter: matches open their ancestors and Escape restores the tree", async () => {
  using app = await open(fixture, { width: 1000, height: 700, platform: "macos" });
  await app.press("role:button[filter]");
  await app.press("role:button[Filter]");
  await app.type("id:files-filter", "debounce");
  expect(names(app)).toEqual(["src", "lib", "debounce.ts"]);
  expect(app.accessibility("role:treeitem[src]")?.expanded).toBe(true);
  await app.keyboard.press("escape");
  expect(names(app)).toEqual(["src", "README.md", "config.json", "assets"]);
  expect(app.count("id:files-filter")).toBe(0);
});

test("FilesViewer Loading: opening an unloaded folder exposes a disabled loading row", async () => {
  using app = await open("./fixtures/files-stories.tsx", { platform: "macos", width: 1000, height: 700 });
  await app.press("role:button[loading]");
  await app.press("role:treeitem[src]");
  await app.keyboard.press("right");
  expect(app.count("text:Loading…") > 0).toBe(true);
  expect(app.enabled("role:treeitem[Loading…]")).toBe(false);
});
test("FilesViewer LongListInView: repeated arrows keep selected rows within the padded viewport", async () => {
  using app = await open("./fixtures/files-stories.tsx", { platform: "macos", width: 1000, height: 700 });
  await app.press("role:button[long]");
  await app.press("role:treeitem[file-000.txt]");
  const check = (i: number) => {
    const row = app.layout(`role:treeitem[file-${String(i).padStart(3, "0")}.txt]`)!,
      box = app.layout("role:tree[Files]")!;
    // Inside the list's padding, as agentui's story checks it: its `p-1`, 4 points (the TSX
    // library's list was padded 8).
    expect(row.y >= box.y + 4 - 0.5).toBe(true);
    expect(row.y + row.height <= box.y + box.height - 4 + 0.5).toBe(true);
    expect(app.accessibility(`role:treeitem[file-${String(i).padStart(3, "0")}.txt]`)?.selected).toBe(true);
  };
  for (let i = 1; i <= 30; i++) {
    await app.keyboard.press("down");
    check(i);
  }
  for (let i = 29; i >= 0; i--) {
    await app.keyboard.press("up");
    check(i);
  }
});
