// Ports DiffBlock Text/Parsed assertions and checks the parsed-to-native patch boundary.
import { test, open, expect } from "nsh/test";
import { foldDiffFile, parseUnifiedDiff, serializeDiffFiles } from "../../src/components/diff-block";
test("DiffBlock Text: names, counts, rename and binary metadata", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:diff-block");
  // agentui's file header: its name and its counts, two texts; a file without lines says why in its body.
  for (const text of ["src/app.ts", "+2 −1", "old.txt → new.txt", "No lines changed", "image.png", "Binary file"])
    expect(app.texts()).toContain(text);
});
test("DiffBlock Parsed: one wrapped small file with its copy action", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:diff-block");
  await app.press("role:button[Show parsed]");
  expect(app.texts().filter((text) => text === "src/app.ts").length).toBe(1);
  expect(app.texts()).toContain("+2 −1");
  expect(app.texts()).not.toContain("old.txt → new.txt");
  expect(app.count("role:button[Copy]")).toBe(1);
  await app.press("role:button[Copy]");
  expect(app.count("role:button[Copied]")).toBe(1);
});
test("parsed diff round trip preserves paths, offsets, modes and final newline markers", () => {
  const patch =
    'diff --git "a/old name.ts" "b/new name.ts"\nold mode 100644\nnew mode 100755\nsimilarity index 80%\nrename from "old name.ts"\nrename to "new name.ts"\n--- "a/old name.ts"\n+++ "b/new name.ts"\n@@ -20,1 +20,1 @@ function\n-before\n+after\n\\ No newline at end of file\n';
  const files = parseUnifiedDiff(patch);
  expect(parseUnifiedDiff(serializeDiffFiles(files))).toEqual(files);
});

test("DiffBlock Fold: twelve code rows exclude hunk headers and preserve source metadata", () => {
  const file = parseUnifiedDiff(
    "--- a/app.ts\n+++ b/app.ts\n@@ -1,9 +1,9 @@\n" +
      Array.from({ length: 9 }, (_, i) => ` row${i + 1}`).join("\n") +
      "\n@@ -14,13 +14,13 @@\n" +
      Array.from({ length: 13 }, (_, i) => ` later${i + 1}`).join("\n") +
      "\n",
  )[0]!;
  const cut = foldDiffFile(file, 12);
  expect(cut.hunks.map((h) => h.lines.length)).toEqual([9, 3]);
  expect(cut.hunks[1]!.header).toBe(file.hunks[1]!.header);
  expect(file.hunks[1]!.lines.length).toBe(13);
  expect(foldDiffFile(file, 9).hunks.length).toBe(1);
  expect(parseUnifiedDiff(serializeDiffFiles([cut]))[0]!.hunks.map((h) => h.lines.length)).toEqual([9, 3]);
});
test("DiffBlock FoldEach: independent file footers expand collapse and leave short files unfolded", async () => {
  const app = await open("./fixtures/diff-fold.tsx", { width: 900, height: 1200 });
  expect(app.count("role:button[Expand (22 rows)]")).toBe(1);
  expect(app.count("role:button[Expand (18 rows)]")).toBe(1);
  expect(app.count("role:button[Expand (3 rows)]")).toBe(0);
  expect(app.shows("text:export const item22 = 22;")).toBe(false);
  await app.press("role:button[Expand (22 rows)]");
  expect(app.shows("text:export const item22 = 22;")).toBe(true);
  // agentui `src/components/diff-block.tsx` (af666c4) expands each file's CodeBlock in place (no 322pt inner scroll).
  const last = app.layout("text:export const item22 = 22;")!;
  const footer = app.layout("role:button[Reduce (22 rows)]")!;
  expect(last.y + last.height <= footer.y + 1).toBe(true);
  expect(app.count("role:button[Reduce (22 rows)]")).toBe(1);
  expect(app.count("role:button[Expand (18 rows)]")).toBe(1);
  await app.press("role:button[Fold again]");
  expect(app.count("role:button[Expand (22 rows)]")).toBe(1);
});
