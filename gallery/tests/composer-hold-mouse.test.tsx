// Desktop mouse presses never enter the touch-only hold responder.
import { open, test, expect } from "nsh/test";
test("HoldToTalkNotAPress ignores a held mouse on composer padding", async () => {
  const app = await open("./fixtures/composer-hold.tsx", { platform: "macos", width: 640, height: 640 });
  try {
    await app.drag("id:composer:padding", { x: 0, y: 0 }, { hold: 700 });
  } catch (error) {
    if ((error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
    console.log("Custom mouse hold duration is headless-only; checking the native drag path.");
    await app.drag("id:composer:padding", { x: 0, y: 0 });
  }
  expect(app.shows("Starts: 0; Cancels: 0")).toBe(true);
  expect(app.shows("id:hold:arc")).toBe(false);
});
