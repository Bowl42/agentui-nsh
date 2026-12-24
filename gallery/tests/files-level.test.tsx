// Source file stories verify normalized level prefixes, global override, counts and aligned data columns.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/files-level.tsx",
  options = { platform: "macos" as const, width: 1000, height: 700 };
test("FilesViewer LevelFilterList: normalized prefixes filter one level and global search overrides it", async () => {
  using app = await open(fixture, options);
  for (const name of ["alpha", "parent", "other"]) expect(app.count(`role:treeitem[${name}]`)).toBe(1);
  for (const name of ["beta", "alphablocked"]) expect(app.count(`role:treeitem[${name}]`)).toBe(0);
  expect(app.texts()).toContain("1 of 3 items");
  expect(app.count("text:No matches")).toBe(0);
  expect(app.count("id:files-filter")).toBe(0);
  await app.press("role:treeitem[alpha]");
  await app.keyboard.press("up");
  expect(app.accessibility("role:treeitem[parent]")!.selected).toBe(true);
  await app.type("id:prefix", "");
  await app.keyboard.press("mod+a");
  await app.type("id:prefix", "zz");
  expect(app.texts()).toContain("No matches");
  await app.press("role:button[Filter]");
  await app.type("id:files-filter", "beta");
  expect(app.count("role:treeitem[beta]")).toBe(1);
  expect(app.count("role:treeitem[other]")).toBe(0);
  expect(app.count("text:No matches")).toBe(0);
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  expect(app.texts()).toContain("No matches");
});
test("FilesViewer CountLevel: nested changes do not affect the top-level item count", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Count]");
  expect(app.texts()).toContain("2 items");
  expect(app.texts().some((s) => s.includes("changed"))).toBe(false);
});
test("FilesViewer ColumnsByData: only supplied metadata columns appear and align with their rows", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Metadata]");
  expect(app.count("role:button[Sort by Size]")).toBe(1);
  expect(app.count("role:button[Sort by Modified]")).toBe(0);
  expect(app.texts()).toContain("45.8 MB");
  const header = app.layout("role:button[Sort by Size]")!,
    value = app.layout("id:files-size:setup.zip")!;
  // agentui's header and rows share the column: the sort button, as wide as its name (an
  // inline-flex button, not the TSX library's full-width one), ends where the values end.
  expect(Math.round(header.x + header.width - (value.x + value.width))).toBe(0);
  expect(header.width <= value.width).toBe(true);
});

test("FilesViewer LevelFilter: a normalized prefix filters only its column and global search takes precedence", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Columns]");
  for (const name of ["alpha", "parent", "other"]) expect(app.count(`role:option[${name}]`)).toBe(1);
  for (const name of ["beta", "alphablocked"]) expect(app.count(`role:option[${name}]`)).toBe(0);
  expect(app.texts()).toContain("1 of 3 items");
  await app.press("role:option[alpha]");
  await app.keyboard.press("up");
  expect(app.accessibility("role:option[alpha]")!.selected).toBe(true);
  await app.type("id:prefix", "");
  await app.keyboard.press("mod+a");
  await app.type("id:prefix", "zz");
  expect(app.texts()).toContain("No matches");
  await app.press("role:button[Filter]");
  await app.type("id:files-filter", "beta");
  expect(app.count("role:option[beta]")).toBe(1);
  expect(app.count("role:option[other]")).toBe(0);
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  expect(app.texts()).toContain("No matches");
});
