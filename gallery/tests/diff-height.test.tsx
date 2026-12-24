// Checks compact short patches and folded long patches per agentui `src/components/diff-block.tsx` (af666c4).
import { test, open, expect } from "nsh/test";
test("short diff fits its rows without folding", async () => {
  using app = await open("fixtures/diff-height.tsx", { width: 800, height: 800 });
  const before = app.layout("id:short")!;
  expect(before.height).toBeLessThan(160);
  expect(app.shows("id:short >> text:const row3 = 3;")).toBe(true);
});
test("long diff folds to its line cap and expands to its final row", async () => {
  using app = await open("fixtures/diff-height.tsx", { width: 800, height: 800 });
  const folded = app.layout("id:long")!;
  expect(folded.height).toBeLessThan(400);
  expect(app.shows("id:long >> text:const row100 = 100;")).toBe(false);
  await app.press("id:long >> role:button[Show all 100 lines]");
  expect(app.shows("id:long >> text:const row100 = 100;")).toBe(true);
  expect(app.layout("id:long")!.height).toBeGreaterThan(folded.height);
});
