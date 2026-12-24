// Ports one-file source gutter ordering and caller-owned fold labels.
import { test, open, expect } from "nsh/test";
test("OneFile uses the caller's move label", async () => {
  using app = await open("fixtures/changes-one.tsx", { width: 800, height: 700, storage: { mode: "moved" } });
  expect(app.shows("role:group[From old to new]")).toBe(true);
});
test("native diff preserves both old and new source number columns", async () => {
  using app = await open("fixtures/changes-one.tsx", { width: 800, height: 700, storage: { mode: "both" } });
  expect(app.shows("role:group[config.ts]")).toBe(true);
  // agentui's gutter is one text per line (its `data-number`, old then new, each padded to the
  // widest): a removed line's new column and an added line's old column are blank.
  const numbers = app.texts().filter((t) => /^[\d ]+$/.test(t) && /\d/.test(t));
  expect(numbers).toEqual([" 8  8", " 9   ", "10   ", "    9", "   10", "   11", "   12", "11 13"]);
  const eight = app.layout("text:context eight")!,
    oldNine = app.layout("text:old nine")!,
    newNine = app.layout("text:new nine")!;
  expect(oldNine.x).toBe(eight.x);
  expect(newNine.x).toBe(eight.x);
  expect(eight.y).toBeLessThan(oldNine.y);
  expect(oldNine.y).toBeLessThan(newNine.y);
});
test("OneFileFolded forwards the limit and labels into an in-border footer", async () => {
  using app = await open("fixtures/changes-one.tsx", { width: 800, height: 700, storage: { mode: "fold" } });
  const bar = "role:button[Expand 22 rows]";
  expect(app.accessibility(bar)?.expanded).toBe(false);
  expect(app.shows("text:added row 12")).toBe(true);
  expect(app.shows("text:added row 13")).toBe(false);
  const group = app.layout("role:group[config.ts]")!,
    foot = app.layout(bar)!;
  expect(Math.abs(foot.y + foot.height - (group.y + group.height - 1))).toBeLessThanOrEqual(1);
  await app.press(bar);
  expect(app.accessibility("role:button[Reduce 22 rows]")?.expanded).toBe(true);
  // Open, agentui's block shows every line (it does not scroll within).
  expect(app.shows("text:added row 22")).toBe(true);
  await app.press("role:button[Collapse file]");
  expect(app.accessibility(bar)?.expanded).toBe(false);
});
