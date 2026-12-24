// Source MarkAtTheEnd keeps the status at rest and moves it beside the revealed More action.
import { test, open, expect } from "nsh/test";
test("MarkAtTheEnd reveals More on keyboard focus and pointer hover without covering status", async () => {
  const app = await open("fixtures/sidebar-row-actions.tsx", { platform: "macos", width: 1000, height: 800 });
  const row = "role:button[Review app · Running]",
    more = "role:button[More for Review app]";
  expect(app.count(more)).toBe(0);
  const resting = app.layout("label:Running")!;
  const bounds = app.layout(row)!;
  expect(bounds.x + bounds.width - resting.x - resting.width).toBeLessThanOrEqual(12);
  await app.keyboard.press("tab");
  expect(app.count(more)).toBe(1);
  const status = app.layout("label:Running")!,
    action = app.layout(more)!;
  expect(status.x + status.width).toBeLessThanOrEqual(action.x);
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.count("role:menuitem[Rename]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.keyboard.press("tab");
  await app.hover("role:button[Outside]");
  expect(app.count(more)).toBe(0);
  await app.hover(row);
  expect(app.count(more)).toBe(1);
});
