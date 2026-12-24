// Source HiddenThenShown and Filtered assertions against native recycled row geometry.
import { test, open, expect, type App } from "nsh/test";
const visible = (app: App) => {
  const bounds = app.layout("id:virtual-items")!;
  return app
    .texts()
    .filter((t) => /^Item \d+$/.test(t))
    .filter((t) => {
      const box = app.layout(`text:${t}`);
      return box && box.y + box.height > bounds.y && box.y < bounds.y + bounds.height;
    });
};
const nonoverlap = (app: App) => {
  const boxes = visible(app)
    .map((t) => app.layout(`text:${t}`)!)
    .sort((a, b) => a.y - b.y);
  expect(boxes.length > 2).toBe(true);
  for (let i = 1; i < boxes.length; i++) expect(boxes[i]!.y >= boxes[i - 1]!.y + boxes[i - 1]!.height - 0.5).toBe(true);
};
test("VirtualList HiddenThenShown: variable row positions survive hiding without unmounting", async () => {
  using app = await open("./fixtures/virtual-list-stories.tsx", { width: 900, height: 700 });
  await app.press("role:button[Go to item 5000]");
  await app.wait(200);
  const before = visible(app);
  expect(before).toContain("Item 5000");
  nonoverlap(app);
  await app.press("role:button[Hide]");
  expect(app.count("id:virtual-items")).toBe(0);
  await app.press("role:button[Show]");
  await app.wait(200);
  expect(visible(app)).toEqual(before);
  nonoverlap(app);
});
test("VirtualList Filtered: filtering at the end clamps to populated nonoverlapping rows", async () => {
  using app = await open("./fixtures/virtual-list-stories.tsx", { width: 900, height: 700 });
  await app.press("role:button[Jump to last]");
  await app.wait(200);
  expect(visible(app)).toContain("Item 10000");
  await app.type("id:list-filter", "99");
  await app.wait(200);
  expect(visible(app).every((t) => t.includes("99"))).toBe(true);
  nonoverlap(app);
});
