// Rechecks a previously missing native Escape route with a focused sheet input.
import { test, open, expect } from "nsh/test";
test("Sheet closes on Escape while its input has focus", async () => {
  using app = await open("fixtures/overlay-stories.tsx", { platform: "macos" });
  await app.press("id:sheet-trigger");
  await app.waitFor("id:sheet-input");
  await app.type("id:sheet-input", "example");
  await app.keyboard.press("escape");
  await app.wait(400);
  expect(app.count("id:sheet-input")).toBe(0);
});
