// Source Disabled play plus rejection of edits and completion callbacks.
import { test, open, expect } from "nsh/test";
test("disabled OTP retains partial code without changes or completion", async () => {
  const app = await open("fixtures/otp-disabled.tsx", { platform: "macos" });
  expect(app.enabled("id:otp")).toBe(false);
  await expect(app.press("id:otp")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  await app.keyboard.press("tab");
  await app.keyboard.press("4");
  expect(app.value("id:otp")).toBe("123");
  expect(app.texts()).toContain("Changes: 0, completions: 0");
});
