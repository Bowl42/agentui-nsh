// Source sidebar plays run without pointer focus or gallery navigation shortcuts.
import { test, open, expect } from "nsh/test";
test("sidebar workspace menu and collapse trigger are reachable in keyboard order", async () => {
  const app = await open("fixtures/sidebar-keyboard-ui.tsx", { platform: "macos" });
  expect(app.count("role:link[Summarise inbox]")).toBe(1);
  await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Workspace: acme]")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.press("role:menuitem[Research]");
  await app.wait(250);
  expect(app.count("role:button[Workspace: Research]")).toBe(1);
  await app.keyboard.press("tab");
  await app.keyboard.press("a");
  expect(app.value("label:Search chats")).toBe("a");
  await app.keyboard.press("tab");
  expect(app.viewStyle("role:link[Summarise inbox]")?.opacity).toBe(0.75);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.count("id:sidebar")).toBe(0);
  await app.keyboard.press("ctrl+b");
  expect(app.count("id:sidebar")).toBe(1);
  expect(app.value("label:Search chats")).toBe("a");
});
test("collapsed sidebar second Tab focuses Agents and shows its tooltip", async () => {
  const app = await open("fixtures/sidebar-icon-keyboard-ui.tsx", { platform: "macos" });
  const before = app.layout("id:sidebar")!.width;
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Agents]")?.opacity).toBe(0.75);
  expect(app.count("text:Agents")).toBe(1);
  await app.hover("role:button[Agents]");
  await app.wait(400);
  expect(app.count("text:Agents")).toBe(1);
  await app.press("id:toggle");
  expect(app.layout("id:sidebar")!.width).toBeGreaterThan(before);
});
