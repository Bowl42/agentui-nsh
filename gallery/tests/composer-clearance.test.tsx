// The whole composer bounds the popup; selection returns focus to its original trigger.
import { open, test, expect } from "nsh/test";
test("ClearOfTheComposer leaves eight points and restores the changed trigger", async () => {
  const app = await open("./fixtures/composer-clearance.tsx", { platform: "macos", width: 720, height: 640 });
  await app.press("id:mode");
  await app.waitFor("role:dialog[Mode]");
  await app.wait(200);
  const frame = app.layout("id:composer:frame")!,
    popup = app.layout("role:dialog[Mode]")!;
  // agentui's popup is the list's own surface.
  expect(Math.round(frame.y - popup.y - popup.height)).toBe(8);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.wait(250);
  expect(app.shows("Mode: Plan")).toBe(true);
  await app.keyboard.press("space");
  await app.waitFor("role:dialog[Mode]");
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.keyboard.press("space");
  await app.waitFor("role:dialog[Mode]");
});
