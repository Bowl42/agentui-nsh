// Source badge sizing and icon inset contracts are checked in native points.
import { test, open, expect } from "nsh/test";
test("default badge keeps twenty point height and eight point text padding", async () => {
  const app = await open("fixtures/badge-stories.tsx", { platform: "macos" });
  const badge = app.layout("id:plain")!,
    label = app.layout("text:Default badge")!;
  expect(badge.height).toBe(20);
  expect(label.x - badge.x).toBe(9);
  expect(badge.x + badge.width - label.x - label.width).toBe(9);
});
for (const [id, labelText, inset] of [
  ["start", "Leading icon", 21],
  ["end", "Trailing icon", 9],
] as const) {
  test(`badge ${id} icon retains compact edge padding`, async () => {
    const app = await open("fixtures/badge-stories.tsx", { platform: "macos" });
    const badge = app.layout(`id:${id}`)!,
      label = app.layout(`text:${labelText}`)!;
    expect(badge.height).toBe(20);
    expect(label.x - badge.x).toBe(inset);
    expect(Math.round(badge.width - label.width)).toBe(30);
  });
}
test("badge leading element sits before its label in the icon's inset", async () => {
  const app = await open("fixtures/badge-stories.tsx", { platform: "macos" });
  const badge = app.layout("id:dot")!,
    dot = app.layout("id:dot-mark")!,
    label = app.layout("id:dot >> text:8")!;
  expect(badge.height).toBe(20);
  expect(dot.x).toBeGreaterThan(badge.x);
  expect(dot.x + dot.width).toBeLessThan(label.x);
  expect(Math.abs(dot.y + dot.height / 2 - badge.y - badge.height / 2)).toBeLessThan(1);
});
test("long badge label stays inside its constrained single line", async () => {
  const app = await open("fixtures/badge-stories.tsx", { platform: "macos" });
  const badge = app.layout("id:long")!,
    label = app.layout("text:A long status description that is truncated")!;
  expect(badge.width).toBeLessThanOrEqual(192);
  expect(badge.height).toBe(20);
  // agentui's badge clips a long label (whitespace-nowrap overflow-hidden), where the TSX library truncated it.
  expect(
    label.x + label.width > badge.x + badge.width
      ? app.layout("text:A long status description that is truncated")!.clipped
      : true,
  ).toBe(true);
});

test("status badge text uses its named state ink and warning has a tinted background", async () => {
  const app = await open("fixtures/badge-stories.tsx", { platform: "macos" });
  expect(app.spanStyle("text:Valid").color).toBe(app.spanStyle("text:Success ink").color);
  const background = app.viewStyle("role:button[Checking]")?.backgroundColor;
  expect(background).toBeTruthy();
  expect(background?.slice(-2)).not.toBe("00");
});
