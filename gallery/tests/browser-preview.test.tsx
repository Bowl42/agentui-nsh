// Source TabCard exposes caller preview/location on pointer hover, never from keyboard focus.
import { test, open, expect } from "nsh/test";
test("Browser TabCard: hovering follows the tab and keyboard focus leaves cards closed", async () => {
  using app = await open("./fixtures/browser-preview.tsx", { width: 1000, height: 700, platform: "macos" });
  await app.hover("role:tab[Changes]");
  await app.waitFor("id:browser-tab-card");
  expect(app.count("id:custom-preview")).toBe(1);
  await app.hover("role:tab[Browser]");
  await app.wait(750);
  expect(app.count("id:custom-preview")).toBe(0);
  expect(app.texts()).toContain("https://example.com/");
  await app.hover("text:Browser content");
  await app.wait(200);
  expect(app.count("id:browser-tab-card")).toBe(0);
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.wait(750);
  expect(app.count("id:browser-tab-card")).toBe(0);
  await app.hover("role:tab[Changes]");
  await app.waitFor("id:browser-tab-card");
  await app.drag("role:tab[Changes]", { x: 60, y: 0 });
  await app.wait(200);
  expect(app.count("id:browser-tab-card")).toBe(0);
});
