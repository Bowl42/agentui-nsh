// Ports Command search/empty/recovery and Dialog Escape play interactions.
import { test, open, expect } from "nsh/test";
test("command filters selects a stable id and recovers from empty results", async () => {
  const app = await open("./fixtures/command-stories.tsx", { platform: "macos", width: 800, height: 640 });
  await app.type("label:Search commands", "agen");
  expect(app.count("role:option[Calendar]")).toBe(0);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: agents");
  await app.keyboard.press("mod+a");
  await app.type("label:Search commands", "zzz");
  expect(app.texts()).toContain("No results found.");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  expect(app.count("role:option[Calendar]")).toBe(1);
  expect(app.enabled("role:option[Calculator]")).toBe(false);
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: profile");
});
test("command dialog Escape dismisses and restores its trigger", async () => {
  const app = await open("./fixtures/command-stories.tsx", { platform: "macos", width: 800, height: 640 });
  for (let n = 0; n < 5 && app.viewStyle("id:open")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:open")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.wait(400);
  expect(app.count("role:dialog[Command Palette]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(400);
  expect(app.count("role:dialog[Command Palette]")).toBe(0);
  await app.keyboard.press("enter");
  expect(app.count("role:dialog[Command Palette]")).toBe(1);
});
