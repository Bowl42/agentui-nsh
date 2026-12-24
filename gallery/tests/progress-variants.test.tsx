// Source value matrix and file-list labels; numeric AX ranges remain a separate host gap.
import { test, open, expect } from "nsh/test";
test("progress values retain five independent named percentages", async () => {
  const app = await open("fixtures/progress-variants.tsx");
  for (const value of [0, 25, 50, 75, 100]) {
    expect(app.count(`role:progressbar[Step ${value}]`)).toBe(1);
    expect(app.texts()).toContain(`${value}%`);
    expect(app.layout(`role:progressbar[Step ${value}]`)!.width).toBeGreaterThan(0);
  }
});
test("progress visible label names its bar while explicit naming wins", async () => {
  const app = await open("fixtures/progress-variants.tsx");
  expect(app.count("role:progressbar[Upload progress]")).toBe(1);
  expect(app.texts()).toContain("56%");
  expect(app.count("role:progressbar[Explicit name]")).toBe(1);
  expect(app.count("role:progressbar[Visible label]")).toBe(0);
});
test("file progress rows preserve independent names values and remaining time", async () => {
  const app = await open("fixtures/progress-variants.tsx");
  for (const [name, value, remaining] of [
    ["transcript.md", 45, "2m 30s"],
    ["embeddings.parquet", 78, "45s"],
    ["tools.json", 100, "Complete"],
  ] as const) {
    expect(app.count(`role:progressbar[${name}]`)).toBe(1);
    expect(app.texts()).toContain(`${value}%`);
    expect(app.texts()).toContain(remaining);
  }
});
