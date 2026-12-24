// Ports details trigger, Escape, activation and phone containment contracts.
import { expect, open, test } from "nsh/test";
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
test("Popover toggles Details and restores its trigger after Escape", async () => {
  // Headless open defaults to iOS even at desktop widths.
  using app = await open("./fixtures/details-popup.tsx", { platform: "macos", width: 900, height: 800 });
  expect(app.count("role:region[Details]")).toBe(0);
  expect(app.accessibility("role:button[Details]")?.expanded).toBe(false);
  await app.press("role:button[Details]");
  expect(app.shows("role:dialog[Details]")).toBe(true);
  expect(app.count("label:Resize sheet")).toBe(0);
  await app.press("Changes");
  expect(app.texts()).toContain("Actions: 1");
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:dialog[Details]") === 0);
  expect(app.accessibility("role:button[Details]")?.expanded).toBe(false);
  await app.keyboard.press("space");
  expect(app.shows("role:dialog[Details]")).toBe(true);
  await app.press("role:button[Details]");
  await app.waitUntil(() => app.count("role:dialog[Details]") === 0);
});
iosTest("Phone opens Details within the actual safe window bounds", async () => {
  using app = await openPhoneGeometry("./fixtures/details-popup.tsx", { width: 390, height: 844 });
  expect(app.count("role:region[Details]")).toBe(0);
  await app.press("role:button[Details]");
  await app.waitUntil(() => app.shows("role:dialog[Details]"));
  expect(app.count("label:Resize sheet")).toBe(1);
  const bounds = app.layout("role:dialog[Details]")!,
    { window } = phoneMetrics(app);
  expect(bounds.x).toBeGreaterThan(-1);
  expect(bounds.x + bounds.width).toBeLessThan(window.width + 1);
});
