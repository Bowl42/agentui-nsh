// Source menu keyboard selection, disabled entries, check/radio state and submenu behavior.
// agentui's composition: an item's name is its text, the shortcut's included (the DOM's text
// content).
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";

test("phone dropdown opens a bottom sheet with a draggable title", async () => {
  const app = await openPhone("./fixtures/dropdown-menu.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("id:trigger");
  await app.wait(400);
  const sheet = app.layout("role:menu")!;
  expect(sheet.y + sheet.height).toBe(844);
  expect(sheet.width).toBe(390);
  expect(app.layout("id:menu-sheet-header")?.height).toBe(48);
  expect(app.texts()).toContain("Document actions");
  await app.drag("id:menu-sheet-header", { x: 0, y: 220 });
  await app.wait(400);
  expect(app.count("role:menu")).toBe(0);
});

test("menu keyboard opens selects and restores trigger focus", async () => {
  const app = await open("./fixtures/dropdown-menu.tsx", { platform: "macos", width: 640, height: 480 });
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:trigger")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.enabled("role:menuitem[Unavailable]")).toBe(false);
  expect(app.layout("role:menuitem[Copy Command C]")!.height).toBe(32);
  expect(app.texts()).toContain("Command C");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: copy");
  expect(app.viewStyle("id:trigger")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.keyboard.press("escape");
  expect(app.count("role:menuitem[Copy Command C]")).toBe(0);
});
test("menu checkbox and radio choices stay open and update state", async () => {
  const app = await open("./fixtures/dropdown-menu.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("id:trigger");
  expect(app.accessibility("role:menuitemcheckbox[Show details]")?.checked).toBe("true");
  await app.press("role:menuitemcheckbox[Show details]");
  expect(app.accessibility("role:menuitemcheckbox[Show details]")?.checked).toBe("false");
  await app.press("role:menuitemradio[Pro]");
  expect(app.accessibility("role:menuitemradio[Pro]")?.checked).toBe("true");
  expect(app.accessibility("role:menuitemradio[Basic]")?.checked).toBe("false");
});
test("menu submenu opens and selects its child action", async () => {
  const app = await open("./fixtures/dropdown-menu.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("id:trigger");
  await app.press("role:menuitem[More]");
  await app.wait(200);
  await app.press("role:menuitem[Duplicate]");
  expect(app.texts()).toContain("Selected: duplicate");
});

test("menu submenu Right enters and Left returns to its trigger", async () => {
  const app = await open("./fixtures/dropdown-menu.tsx", { platform: "macos", width: 640, height: 480 });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  for (let n = 0; n < 4; n++) await app.keyboard.press("down");
  await app.keyboard.press("right");
  expect(app.count("role:menuitem[Duplicate]")).toBe(1);
  await app.keyboard.press("left");
  expect(app.count("role:menuitem[Duplicate]")).toBe(0);
  await app.keyboard.press("right");
  expect(app.count("role:menuitem[Duplicate]")).toBe(1);
});

test("menu Down on its focused trigger opens it on the first item", async () => {
  const app = await open("./fixtures/dropdown-menu.tsx", { platform: "macos", width: 640, height: 480 });
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  expect(app.count("role:menu")).toBe(1);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: copy");
});
