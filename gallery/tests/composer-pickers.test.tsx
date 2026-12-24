// Real picker callbacks share settings with the compact tool sheet.
import { test, open, expect } from "nsh/test";
test("Sheet retains Permissions across native dismissal and reopening", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  await app.press("label:Add and settings");
  // The custom field and the folded toolbar select share one sheet entry.
  const sheet = "role:dialog[Add and settings]";
  await app.waitFor(sheet);
  expect(app.count(`${sheet} >> label:Permissions: Ask first`)).toBe(1);
  await app.press("label:Permissions: Ask first");
  await app.press("text:Read only");
  expect(app.texts()).toContain("Read only");
  await app.keyboard.press("escape");
  await app.wait(450);
  await app.press("label:Add and settings");
  // Native nested dismissal consumes the first reopening press; tracked in parity.
  // Headless opens immediately, so do not press again over its open modal.
  if (!app.texts().includes("Read only")) await app.press("label:Add and settings");
  expect(app.texts()).toContain("Read only");
  await app.waitFor(sheet);
  expect(app.count(`${sheet} >> label:Permissions: Read only`)).toBe(1);
});
