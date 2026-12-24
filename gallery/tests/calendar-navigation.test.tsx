// Source range and caption navigation are exercised through native calendar parts.
import { test, open, expect } from "nsh/test";
test("calendar range picks a start and end across its two visible months", async () => {
  const app = await open("fixtures/calendar-navigation.tsx", { platform: "macos" });
  await app.press("id:range >> role:button[2026-06-25]");
  expect(app.texts()).toContain('Range: ["2026-06-25",null]');
  await app.press("id:range >> role:button[2026-07-10]");
  expect(app.texts()).toContain('Range: ["2026-06-25","2026-07-10"]');
  expect(app.accessibility("id:range >> role:button[2026-06-27]")?.selected).toBe(true);
  expect(app.accessibility("id:range >> role:button[2026-06-24]")?.selected).toBe(false);
});
test("native month and year toggles navigate without changing the selected day", async () => {
  const app = await open("fixtures/calendar-navigation.tsx", { platform: "macos" });
  await app.press("id:single >> role:button[6]");
  await app.press("id:single >> role:button[8]");
  expect(app.texts()).toContain("August");
  expect(app.texts()).toContain("Selected: 2026-06-12");
  await app.press("id:single >> role:button[2026]");
  await app.press("id:single >> role:button[2028]");
  expect(app.count("id:single >> role:button[2028-08-12]")).toBe(1);
  expect(app.texts()).toContain("Selected: 2026-06-12");
});
