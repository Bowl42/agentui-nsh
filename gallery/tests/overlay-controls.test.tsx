// Source side-control, pending-item and own-header plays through native Dialog.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/overlay-controls.tsx",
  options = { width: 900, height: 700, platform: "macos" as const };
test("ViewerOverlay PreviousNext: floating controls select siblings and disable at each boundary", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[View image]");
  await app.press("role:button[Previous image]");
  expect(app.count("role:dialog[App icon]")).toBe(1);
  expect(app.enabled("role:button[Previous image]")).toBe(false);
  for (let i = 0; i < 3; i++) await app.press("role:button[Next image]");
  expect(app.count("role:dialog[Inbox]")).toBe(1);
  expect(app.enabled("role:button[Next image]")).toBe(false);
  const button = app.layout("role:button[Next image]")!,
    stage = app.layout("id:viewer-overlay-stage")!;
  expect(Math.abs(button.x + button.width - stage.x - stage.width + 12) < 1).toBe(true);
  expect(button.y >= stage.y && button.y + button.height <= stage.y + stage.height).toBe(true);
});
test("ViewerOverlay NotReady: four ordered placeholders preserve loading state and selection", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Pending images]");
  expect(app.count("role:navigation[Images] >> role:button")).toBe(4);
  expect(app.accessibility("role:button[Small mark]")?.busy).toBe(true);
  expect(app.count("role:button[Inbox] >> role:image")).toBe(0);
  await app.press("role:button[Inbox]");
  expect(app.count("role:dialog[Inbox]")).toBe(1);
});
test("ViewerOverlay NoToolbar: fallback name and Close share the top row without composer", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[View image]");
  expect(app.count("id:viewer-overlay-bar >> text:Home page")).toBe(1);
  const bar = app.layout("id:viewer-overlay-bar")!,
    close = app.layout("role:button[Close]")!;
  expect(close.y >= bar.y && close.y + close.height <= bar.y + bar.height).toBe(true);
  expect(app.count("role:textbox[Message]")).toBe(0);
  await app.press("role:button[Close]");
  expect(app.count("role:dialog")).toBe(0);
});
