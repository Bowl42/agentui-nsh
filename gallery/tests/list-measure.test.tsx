// Source Remeasures and FractionalHeights assert complete native row frames, not just their labels.
import { test, open, expect, type App } from "nsh/test";
const options = { platform: "macos" as const, width: 800, height: 700 };
function rows(app: App) {
  const room = app.layout("id:measured-list")!;
  return [...new Set(app.texts())]
    .filter((t) => /^Row \d+$/.test(t))
    .map((t) => app.layout(`id:row-${t.slice(4)}`)!)
    .filter((b) => b && b.y + b.height > room.y && b.y < room.y + room.height)
    .sort((a, b) => a.y - b.y);
}
function continuous(app: App) {
  const boxes = rows(app);
  expect(boxes.length > 2).toBe(true);
  for (let i = 1; i < boxes.length; i++)
    expect(Math.abs(boxes[i]!.y - boxes[i - 1]!.y - boxes[i - 1]!.height)).toBeLessThan(1);
}
test("VirtualList Remeasures: notes and reading size remeasure contiguous rows", async () => {
  using app = await open("./fixtures/list-measure.tsx", options);
  continuous(app);
  const before = app.layout("id:row-0")!.height;
  await app.press("role:button[Hide notes]");
  const small = app.layout("id:row-0")!.height;
  expect(small < before).toBe(true);
  continuous(app);
  await app.press("role:button[Large text]");
  expect(app.layout("id:row-0")!.height > small).toBe(true);
  continuous(app);
});
test("VirtualList FractionalHeights: measured fractions do not accumulate clipping at a keyed jump", async () => {
  using app = await open("./fixtures/list-measure.tsx", options);
  await app.press("role:button[Fractional]");
  for (let i = 0; i < 74; i++) {
    try {
      await app.scroll("id:measured-list", 300);
    } catch (error) {
      if (!String(error).includes("cannot scroll")) throw error;
      break;
    }
  }
  await app.press("role:button[Start]");
  await app.press("role:button[Row 480]");
  await app.wait(200);
  continuous(app);
  const room = app.layout("id:measured-list")!,
    row = app.layout("id:row-480")!;
  expect(row.y >= room.y - 0.5).toBe(true);
  expect(row.y + row.height <= room.y + room.height + 0.5).toBe(true);
  expect(Math.min(Math.abs(row.y - room.y), Math.abs(row.y + row.height - room.y - room.height)) <= 1).toBe(true);
}, 60000);
