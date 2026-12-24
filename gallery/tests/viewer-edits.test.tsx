// Source Edits plays verify bounded dragging, Escape reset and icon-only narrow actions.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/viewer-edits.tsx",
  options = { width: 900, height: 700, platform: "macos" as const };
test("Viewer Edits: centered dock clamps dragging to content and Escape resets it", async () => {
  using app = await open(fixture, options);
  const content = app.layout("id:viewer-content")!,
    bar = app.layout("id:viewer-edit-bar")!;
  expect(Math.round(content.y + content.height - bar.y - bar.height)).toBe(12);
  expect(Math.abs(bar.x + bar.width / 2 - content.x - content.width / 2) < 1).toBe(true);
  await app.drag("role:button[Move the bar]", { x: -60, y: -800 });
  const moved = app.layout("id:viewer-edit-bar")!;
  expect(Math.abs(moved.x - bar.x + 60) < 2).toBe(true);
  expect(Math.abs(moved.y - content.y) < 1).toBe(true);
  await app.keyboard.press("escape");
  expect(Math.abs(app.layout("id:viewer-edit-bar")!.x - bar.x) < 1).toBe(true);
});
test("Viewer EditsNarrow: actions retain accessible names while hiding words", async () => {
  using app = await open(fixture, options);
  expect(app.texts()).toContain("Erase");
  await app.press("role:button[Narrow]");
  expect(app.count("role:button[Erase]")).toBe(1);
  expect(app.texts().includes("Erase")).toBe(false);
});
