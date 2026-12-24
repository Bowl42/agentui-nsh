// Headless phone hit-target verification; iOS hardware remains unverified.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/viewer-frame-stories.tsx",
  options = { width: 1000, height: 700 };
test("Viewer Default phone: small tools accept presses in their extended hit areas", async () => {
  let phone;
  try {
    phone = await open(fixture, { ...options, platform: "ios" });
  } catch (error) {
    if (String(error).includes("`platform` is unsupported on --target")) return;
    throw error;
  }
  using app = phone;
  await app.press("role:button[Back]", { position: { x: -7, y: 14 } });
  expect(app.texts()).toContain("Back selected");
});
