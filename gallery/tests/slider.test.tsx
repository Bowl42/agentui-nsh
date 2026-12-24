// Ports source slider key sequences; callback values verify numeric changes absent from test accessibility range fields.
import { test, open, expect } from "nsh/test";
test("slider keyboard steps clamps ranges and updates controlled fractions", async () => {
  const app = await open("fixtures/slider.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.keyboard.press("right");
  expect(app.texts()).toContain("Volume: 52");
  await app.keyboard.press("end");
  expect(app.texts()).toContain("Volume: 100");
  await app.keyboard.press("home");
  expect(app.texts()).toContain("Volume: 0");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.texts()).toContain("Range: [30,50]");
  await app.keyboard.press("tab");
  await app.keyboard.press("left");
  expect(app.texts()).toContain("Range: [30,45]");
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  expect(app.texts()).toContain("Bass: 51");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.texts()).toContain("Temperature: 0.4, 0.7");
});
test("disabled slider refuses pointer changes", async () => {
  const app = await open("fixtures/slider.tsx", { platform: "macos" });
  expect(app.enabled("id:disabled")).toBe(false);
  await expect(app.press("id:disabled")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
});
