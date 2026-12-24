// Disabled Label story retains medium typography and dims without activating its input.
import { test, open, expect } from "nsh/test";
test("disabled label dims without enabling its input", async () => {
  const app = await open("fixtures/label-disabled.tsx", { platform: "macos" });
  expect(app.viewStyle("text:Disabled name")?.effectiveOpacity).toBe(0.5);
  expect(app.viewStyle("text:Enabled name")?.effectiveOpacity).toBe(1);
  expect(app.spanStyle("text:Disabled name").fontWeight).toBe(500);
  // agentui: the label of a disabled control takes no presses (pointer-events-none): refused as disabled.
  await expect(app.press("text:Disabled name")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  expect(app.enabled("id:disabled")).toBe(false);
  expect(app.value("id:disabled")).toBe("sam");
  expect(app.texts()).toContain("Changes: 0");
  await expect(app.press("id:disabled")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
});
