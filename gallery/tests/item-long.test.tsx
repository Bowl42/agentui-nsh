// Native layout verifies source long titles stay on one line and leave metadata clear.
import { test, open, expect } from "nsh/test";
test("item plain and linked long titles stay on one line within their columns", async () => {
  const app = await open("fixtures/item-long.tsx");
  for (const id of ["flex", "grid", "link"]) {
    const box = app.layout(`id:${id}`)!,
      title = app.layout(`id:${id}-title`)!;
    expect(title.height).toBe(20);
    expect(title.x + title.width).toBeLessThanOrEqual(box.x + box.width);
  }
});
test("item split long title stays within content and before metadata", async () => {
  const app = await open("fixtures/item-long.tsx");
  const title = app.layout("id:column-title")!,
    content = app.layout("id:column-content")!,
    meta = app.layout("id:column-meta")!;
  expect(title.x + title.width).toBeLessThanOrEqual(content.x + content.width);
  expect(title.x + title.width).toBeLessThanOrEqual(meta.x);
  expect(title.height).toBe(20);
});
test("item image media preserves forty thirty-two and twenty-four point sizes", async () => {
  const app = await open("fixtures/item-long.tsx");
  for (const [size, points] of [
    ["default", 40],
    ["sm", 32],
    ["xs", 24],
  ] as const) {
    const box = app.layout(`id:image:${size}`)!;
    expect(box.width).toBe(points);
    expect(box.height).toBe(points);
  }
  expect(app.count("label:Planner agent")).toBe(3);
});
