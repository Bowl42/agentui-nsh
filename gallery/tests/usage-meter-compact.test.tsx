// Source ListCompact checks native progress semantics and the shared row geometry.
import { test, open, expect } from "nsh/test";
test("ListCompact keeps each reset on its row and aligns the bars", async () => {
  const app = await open("./fixtures/usage-meter-compact.tsx", { platform: "macos", width: 560, height: 300 });
  const names = ["5 hours", "Week", "Opus this week"];
  const bars = names.map((name) => app.layout(`id:windows:meter:${name}`)!);
  expect(app.accessibility("id:windows:meter:5 hours")?.label).toBe("5 hours");
  expect(app.accessibility("id:windows:meter:5 hours")?.value).toBe("94%");
  expect(new Set(bars.map((b) => b.x)).size).toBe(1);
  expect(new Set(bars.map((b) => b.width)).size).toBe(1);
  expect(bars[0]!.width >= 32).toBe(true);
  for (const [name, detail] of [
    ["5 hours", "Resets in 2h"],
    ["Week", "Resets Monday"],
  ]) {
    const row = app.layout(`id:windows:row:${name}`)!,
      text = app.layout(`text:${detail}`)!;
    expect(Math.abs(row.y + row.height / 2 - text.y - text.height / 2) <= 1).toBe(true);
  }
});
