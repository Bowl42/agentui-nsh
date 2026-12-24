// Source table column summaries, selected-column sorting and long-grid keyboard navigation.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/table-viewer-data.tsx",
  options = { platform: "macos" as const, width: 900, height: 700 };
test("TableViewer Default: column types sums and selected-cell payload survive native arrow navigation", async () => {
  using app = await open(fixture, options);
  expect(app.texts()).toContain("1,284 rows · 4 columns · CSV");
  expect(app.count("role:columnheader[seats num]")).toBe(1);
  expect(app.count("role:columnheader[plan text]")).toBe(1);
  await app.press("role:cell[1,940]");
  expect(app.texts()).toContain("Row 4 · seats");
  expect(app.texts()).toContain("Sum 8,822");
  await app.keyboard.press("left");
  await app.keyboard.press("down");
  expect(app.texts()).toContain("Row 5 · price");
  await app.keyboard.press("up");
  await app.keyboard.press("right");
  await app.press("role:button[Add to chat]");
  expect(JSON.parse(app.accessibility("id:table-sent")!.name)).toEqual({
    row: 3,
    column: 3,
    value: "1,940",
    name: "seats",
  });
});
// agentui's picked cell is a row of `rows`, kept through a sort (the TSX library kept its place
// on screen): "@" gives the same cell each time, and the rows' order is read from where they are.
test("TableViewer Sort: selected-column toolbar cycles ascending descending and caller order", async () => {
  using app = await open(fixture, options);
  const y = (cell: string) => app.layout(`role:cell[${cell}]`)!.y;
  await app.press("role:cell[1,204]");
  await app.press("role:button[Sort by seats, ascending]");
  expect(y("12") < y("1,204") && y("1,204") < y("3,881")).toBe(true);
  await app.press("role:button[Add to chat]");
  expect(JSON.parse(app.accessibility("id:table-sent")!.name).value).toBe("1,204");
  await app.press("role:button[Sort by seats, descending]");
  expect(y("3,881") < y("1,204") && y("1,204") < y("12")).toBe(true);
  // agentui's button names the sort it makes next: after descending, ascending again (it clears).
  await app.press("role:button[Sort by seats, ascending]");
  expect(y("1,204") < y("3,881") && y("3,881") < y("612")).toBe(true);
  await app.press("role:button[Add to chat]");
  expect(JSON.parse(app.accessibility("id:table-sent")!.name).value).toBe("1,204");
});
