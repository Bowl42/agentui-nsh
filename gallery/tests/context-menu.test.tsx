// Source context-menu secondary-click, keyboard dismissal and persistent choice stories.
// agentui's composition: an item's name is its text, the shortcut's included (the DOM's text
// content), as the dropdown menu's.
import { test, open, expect } from "nsh/test";
test("context menu right click opens icon shortcut rows and keyboard selects", async () => {
  const app = await open("fixtures/context-menu.tsx", { platform: "macos" });
  await app.rightClick("id:trigger");
  expect(app.count("role:menuitem[Copy Command C]")).toBe(1);
  expect(app.texts()).toContain("Command C");
  expect(app.enabled("role:menuitem[Unavailable]")).toBe(false);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: copy");
  expect(app.count("role:menuitem[Copy Command C]")).toBe(0);
  await app.rightClick("id:trigger");
  await app.keyboard.press("escape");
  expect(app.count("role:menuitem[Copy Command C]")).toBe(0);
});
test("context menu checkbox radio and submenu actions remain independent", async () => {
  const app = await open("fixtures/context-menu.tsx", { platform: "macos" });
  await app.rightClick("id:trigger");
  await app.press("role:menuitemcheckbox[Show details]");
  expect(app.accessibility("role:menuitemcheckbox[Show details]")?.checked).toBe("false");
  await app.press("role:menuitemradio[Pro]");
  expect(app.accessibility("role:menuitemradio[Pro]")?.checked).toBe("true");
  expect(app.accessibility("role:menuitemradio[Basic]")?.checked).toBe("false");
  expect(app.count("id:rich-more")).toBe(1);
  await app.press("role:menuitem[More]");
  await app.wait(200);
  await app.press("role:menuitem[Duplicate]");
  expect(app.texts()).toContain("Selected: duplicate");
  await app.rightClick("id:trigger");
  expect(app.count("id:rich-more")).toBe(1);
  expect(app.count("role:menuitem[Duplicate]")).toBe(0);
  await app.press("role:menuitem[More]");
  await app.wait(200);
  expect(app.count("role:menuitem[Duplicate]")).toBe(1);
});

test("context menu arrows skip disabled rows and toggle checked choices", async () => {
  const app = await open("fixtures/context-menu.tsx", { platform: "macos" });
  await app.rightClick("id:trigger");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("space");
  expect(app.accessibility("role:menuitemcheckbox[Show details]")?.checked).toBe("false");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:menuitemradio[Pro]")?.checked).toBe("true");
  await app.keyboard.press("escape");
  await app.rightClick("id:trigger");
  await app.keyboard.press("up");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: remove");
});
