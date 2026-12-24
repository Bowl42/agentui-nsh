// Masonry and heading stories verify native placement, culling and spatial key navigation.
import { test, open, expect, type App } from "nsh/test";
const fixture = "./fixtures/grid-irregular.tsx",
  options = { width: 900, height: 700, platform: "macos" as const };
function cells(app: App) {
  return Array.from({ length: 200 }, (_, i) => app.layout(`id:grid-cell:${i}`)).filter((box) => !!box);
}
test("VirtualGrid Masonry: four equal shortest columns retain aspect ratios and cull distant cells", async () => {
  using app = await open(fixture, options);
  await app.wait(100);
  const boxes = cells(app);
  expect(boxes.length > 4 && boxes.length < 100).toBe(true);
  expect(new Set(boxes.map((b) => Math.round(b.x))).size).toBe(4);
  expect(new Set(boxes.map((b) => Math.round(b.width))).size).toBe(1);
  const tall = app.layout("id:grid-cell:3")!;
  expect(Math.abs(tall.height / tall.width - 3) < 0.05).toBe(true);
  for (const x of new Set(boxes.map((b) => b.x))) {
    const col = boxes.filter((b) => b.x === x).sort((a, b) => a.y - b.y);
    for (let i = 1; i < col.length; i++)
      expect(Math.abs(col[i].y - col[i - 1].y - col[i - 1].height - 8) < 1).toBe(true);
  }
});
test("VirtualGrid MasonryKeys: down stays in the same column and up returns", async () => {
  using app = await open(fixture, options);
  await app.press("id:grid-cell:0");
  const first = app.layout("id:grid-cell:0")!;
  await app.keyboard.press("down");
  const key = app.accessibility("id:focused")!.name,
    next = app.layout(`id:grid-cell:${key}`)!;
  expect(next.x).toBe(first.x);
  expect(next.y > first.y).toBe(true);
  await app.keyboard.press("up");
  expect(app.accessibility("id:focused")!.name).toBe("0");
});
test("VirtualGrid Headings: full-width rows break groups and keyboard skips headings", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Headings]");
  await app.wait(100);
  const heading = app.layout("id:grid-cell:yesterday")!;
  expect(heading.width).toBe(624);
  expect(app.layout("id:grid-cell:6")!.x).toBe(app.layout("id:grid-cell:0")!.x);
  expect(app.layout("id:grid-cell:6")!.y >= heading.y + heading.height).toBe(true);
  await app.press("id:grid-cell:4");
  await app.keyboard.press("down");
  expect(["6", "7"]).toContain(app.accessibility("id:focused")!.name);
  await app.keyboard.press("up");
  expect(app.accessibility("id:focused")!.name).toBe("4");
  await app.press("id:grid-cell:5");
  await app.keyboard.press("right");
  expect(app.accessibility("id:focused")!.name).toBe("6");
  await app.keyboard.press("home");
  expect(app.accessibility("id:focused")!.name).toBe("0");
  await app.keyboard.press("end");
  expect(app.accessibility("id:focused")!.name).toBe("10");
});

test("VirtualGrid irregular distant focus reports newly visible cells and restores Home", async () => {
  using app = await open(fixture, options);
  await app.press("id:grid-cell:0");
  await app.keyboard.press("end");
  await app.wait(100);
  expect(app.accessibility("id:focused")!.name).toBe("199");
  expect(app.accessibility("id:viewable")!.name.split(",")).toContain("199");
  await app.keyboard.press("home");
  await app.wait(100);
  expect(app.accessibility("id:focused")!.name).toBe("0");
  expect(app.accessibility("id:viewable")!.name.split(",")).toContain("0");
});
