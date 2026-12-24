// Source queue state assertions, including command rows that never become editable.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-queue-states.tsx", { platform: "macos", width: 800, height: 700 });
test("Command retains send and remove but no editing on shelf or manager", async () => {
  const app = await start();
  expect(app.shows("id:queue:command >> label:Edit")).toBe(false);
  expect(app.shows("id:queue:last >> label:Edit")).toBe(true);
  await app.press("id:queue:command >> label:Send now");
  expect(app.shows("Sent now: command")).toBe(true);
  expect(app.shows("id:queue:command >> label:Remove")).toBe(true);
  await app.press("Manage queue");
  await app.waitFor("label:Filter");
  expect(app.shows("id:queue:manager:command >> label:Edit")).toBe(false);
  await app.press("label:Select message 2");
  await app.keyboard.press("e");
  expect(app.shows("role:textbox[Edit]")).toBe(false);
  expect(app.shows("Edited: ")).toBe(true);
});
test("Sending names the active first row and removes its reorder handle", async () => {
  const app = await start();
  await app.press("Begin sending");
  expect(app.accessibility("id:queue:first")?.busy).toBe(true);
  expect(app.shows("id:queue:first >> text:Sending…")).toBe(true);
  expect(app.shows("label:Move message 1")).toBe(false);
});
test("Paused explains why while the composer offers Send and resume clears it", async () => {
  const app = await start();
  await app.press("Pause");
  expect(app.shows("role:region[Queue paused · the last turn stopped with an error]")).toBe(true);
  expect(app.shows("label:Send")).toBe(true);
  expect(app.shows("label:Stop")).toBe(false);
  await app.press("Resume");
  expect(app.shows("role:region[3 queued]")).toBe(true);
});
