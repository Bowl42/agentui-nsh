// Controlled close requests must allow the application to veto dismissal.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
test("controlled dialog can veto close button Escape and backdrop", async () => {
  const app = await open("./fixtures/dialog.tsx", { platform: "macos", width: 640, height: 480 });
  await app.wait(200);
  await app.press("role:button[Close]");
  expect(app.texts()).toContain("Requests: 1");
  expect(app.count("role:dialog[Edit item]")).toBe(1);
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("Requests: 2");
  expect(app.count("role:dialog[Edit item]")).toBe(1);
  await app.press("id:dialog:backdrop", { position: { x: 8, y: 8 } });
  expect(app.texts()).toContain("Requests: 3");
  expect(app.count("role:dialog[Edit item]")).toBe(1);
  await app.press("id:save");
  await app.wait(200);
  expect(app.count("role:dialog[Edit item]")).toBe(0);
});

test("dialog wide and full sizes use the source desktop insets", async () => {
  const app = await open("./fixtures/dialog.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.wait(200);
  await app.setViewport(1100, 900);
  await app.press("id:wide");
  const wide = app.layout("id:dialog")!;
  expect(wide.width).toBe(768);
  expect(wide.height).toBe(640);
  await app.press("id:full");
  const full = app.layout("id:dialog")!;
  expect(full.x).toBe(32);
  expect(full.y).toBe(32);
  expect(full.width).toBe(1036);
  expect(full.height).toBe(836);
});

test("dialog form announces description focuses input and restores trigger", async () => {
  const app = await open("./fixtures/overlay-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  for (let n = 0; n < 3 && app.viewStyle("id:dialog-trigger")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.wait(200);
  expect(app.accessibility("role:dialog[Rename item]")?.description).toBe("Choose a new name.");
  expect(app.viewStyle("id:dialog-input")?.opacity).toBe(0.75);
  await app.press("role:button[Close]");
  await app.wait(200);
  expect(app.viewStyle("id:dialog-trigger")?.opacity).toBe(0.75);
});

test("dialog hides X while footer remains available", async () => {
  const app = await open("./fixtures/dialog.tsx", { platform: "macos", width: 640, height: 480 });
  await app.wait(200);
  await app.press("id:hide-close");
  expect(app.count("role:button[Close]")).toBe(0);
  await app.press("id:cancel");
  await app.wait(200);
  expect(app.count("role:dialog[Edit item]")).toBe(0);
});
// agentui: the dialog's own content scrolls (its popup), its footer sticky at its foot. nsh pins
// sticky views on the platform's scroll; the headless engine lays them out unpinned, so the
// footer's place is checked on a development host (scripts/native.sh).
test("tall dialog scrolls while footer stays inside the window", async () => {
  const app = await open("./fixtures/dialog.tsx", { platform: "macos", width: 640, height: 480 });
  await app.wait(200);
  await app.press("id:tall");
  const panel = app.layout("id:dialog")!;
  expect(panel.y >= 16).toBe(true);
  expect(panel.y + panel.height <= 464).toBe(true);
  const first = app.layout("text:Detail 1")!;
  const pinned = !(await isHeadless());
  const footer = app.layout("id:save")!;
  if (pinned) expect(footer.y + footer.height <= 464).toBe(true);
  await app.scroll("id:dialog", 300);
  expect(app.layout("text:Detail 1")!.y < first.y).toBe(true);
  if (pinned) expect(app.layout("id:save")!.y).toBe(footer.y);
});
