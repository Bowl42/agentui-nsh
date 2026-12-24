// Native grid geometry and end callbacks corresponding to the source regular-grid stories.
import { test, open, expect, type App } from "nsh/test";
const fixture = "./fixtures/grid-stories.tsx";
const options = { width: 1000, height: 700, platform: "macos" as const };
const seen = (app: App) => {
  const room = app.layout("id:story-grid")!;
  return app
    .texts()
    .filter((text) => /^Tile \d+$/.test(text))
    .map((text) => ({ text, box: app.layout(`id:grid-cell:${text.slice(5)}`)! }))
    .filter(({ box }) => box && box.y < room.y + room.height && box.y + box.height > room.y);
};
const noOverlap = (app: App) => {
  const cells = seen(app);
  expect(cells.length > 4).toBe(true);
  for (let i = 0; i < cells.length; i++)
    for (let j = i + 1; j < cells.length; j++) {
      const a = cells[i]!.box,
        b = cells[j]!.box;
      expect(
        a.x + a.width <= b.x + 0.5 ||
          b.x + b.width <= a.x + 0.5 ||
          a.y + a.height <= b.y + 0.5 ||
          b.y + b.height <= a.y + 0.5,
      ).toBe(true);
    }
};
test("VirtualGrid Grid: spatial keys and distant Home End retain nonoverlapping rows", async () => {
  using app = await open(fixture, options);
  noOverlap(app);
  await app.press("id:grid-cell:0");
  for (const [key, id] of [
    ["right", 1],
    ["down", 5],
    ["left", 4],
    ["up", 0],
    ["up", 0],
    ["end", 199],
    ["home", 0],
  ] as const) {
    await app.keyboard.press(key);
    await app.wait(100);
    expect(app.texts().some((t) => t.endsWith(`focused ${id}`))).toBe(true);
    expect(seen(app).map((c) => c.text)).toContain(`Tile ${id}`);
  }
  noOverlap(app);
});
test("VirtualGrid TwelveColumns: five candidate widths resolve to four equal columns", async () => {
  using app = await open(fixture, options);
  const cells = seen(app);
  const top = cells[0]!.box.y;
  const row = cells.filter(({ box }) => Math.abs(box.y - top) < 0.5);
  expect(row.length).toBe(4);
  for (const { box } of row) expect(Math.abs(box.width - (800 - 16 - 24) / 4) < 1).toBe(true);
});
test("VirtualGrid EndOnce: repeated end visits request one page", async () => {
  using app = await open(fixture, options);
  expect(app.texts()).toContain("Loads 0; focused ");
  for (let i = 0; i < 3; i++) {
    await app.press("role:button[End]");
    await app.wait(100);
    await app.press("role:button[Start]");
  }
  expect(app.texts()).toContain("Loads 1; focused ");
});
test("VirtualGrid EndKey: stationary reload requests again without moving visible cells", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[End]");
  await app.wait(100);
  const before = seen(app);
  await app.press("role:button[Reload]");
  expect(app.texts()).toContain("Loads 2; focused ");
  expect(seen(app)).toEqual(before);
});
test("VirtualGrid Pages: one appended page per visit near the end", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Pages]");
  // agentui asks as soon as the last item shown (with its 400-point overscan) is within
  // endThreshold (20) of the end: a 60-item page asks for the next at once, then once per visit.
  await app.wait(150);
  expect(app.texts()).toContain("Loads 1; focused ");
  await app.press("role:button[End]");
  await app.wait(150);
  expect(app.texts()).toContain("Loads 2; focused ");
  await app.press("role:button[End]");
  await app.wait(150);
  expect(app.texts()).toContain("Loads 3; focused ");
  noOverlap(app);
});
test("VirtualGrid KeysHidingFilters: distant focus survives hiding and filtering leaves visible cells", async () => {
  using app = await open(fixture, options);
  await app.press("id:grid-cell:0");
  await app.keyboard.press("end");
  await app.wait(100);
  const before = seen(app).map((c) => c.text);
  await app.press("role:button[Hide]");
  await app.press("role:button[Show]");
  expect(seen(app).map((c) => c.text)).toEqual(before);
  await app.type("id:grid-filter", "9");
  await app.wait(100);
  expect(seen(app).length > 0).toBe(true);
  expect(seen(app).every((c) => c.text.includes("9"))).toBe(true);
  noOverlap(app);
});

test("VirtualGrid Relayout: narrow and wide layouts remain separate as reading text grows", async () => {
  using app = await open(fixture, options);
  const columnCount = () => new Set(seen(app).map((c) => Math.round(c.box.x))).size;
  expect(columnCount()).toBe(4);
  await app.press("role:button[Narrow]");
  expect(columnCount()).toBe(2);
  noOverlap(app);
  const before = app.layout("id:caption:0")!.height;
  await app.press("role:button[Large text]");
  expect(app.layout("id:caption:0")!.height > before).toBe(true);
  noOverlap(app);
  await app.press("role:button[Wide]");
  expect(columnCount()).toBe(4);
  noOverlap(app);
});
