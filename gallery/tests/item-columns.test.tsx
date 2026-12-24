// Source Columns and ColumnsNarrowing compare real intrinsic geometry across every row.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/item-columns.tsx";
test("item columns share intrinsic widths across sections and keep sixteen point gaps", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.wait(30);
  const cost = app.layout("id:cost-0")!,
    time = app.layout("id:time-0")!;
  for (let i = 1; i < 3; i++) {
    expect(app.layout(`id:cost-${i}`)!.x).toBe(cost.x);
    expect(app.layout(`id:cost-${i}`)!.width).toBe(cost.width);
    expect(app.layout(`id:time-${i}`)!.x).toBe(time.x);
  }
  expect(time.x - cost.x - cost.width).toBe(16);
  expect(app.layout("id:title-0")!.x - app.layout("id:label-first")!.x).toBe(13);
  expect(app.layout("id:label-second")!.height - app.layout("id:label-first")!.height).toBe(16);
});
test("item container breakpoints remove columns without leaving holes", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.wait(30);
  expect(app.count("id:branch-640")).toBe(1);
  expect(app.count("id:cost-640")).toBe(1);
  expect(app.count("id:branch-480")).toBe(1);
  expect(app.count("id:cost-480")).toBe(0);
  expect(app.count("id:branch-400")).toBe(0);
  expect(app.count("id:cost-400")).toBe(0);
  for (const width of [640, 480, 400]) {
    const row = app.layout(`id:at-${width}`)!,
      time = app.layout(`id:time-${width}`)!;
    expect(row.x + row.width - time.x - time.width).toBe(13);
    if (width !== 400) {
      const prev = app.layout(`id:${width === 640 ? "cost" : "branch"}-${width}`)!;
      expect(time.x - prev.x - prev.width).toBe(16);
    }
  }
});
