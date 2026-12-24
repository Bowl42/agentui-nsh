// Moving the browser's bar preserves native tab activation and a single bar.
import { test, open, expect } from "nsh/test";
test("Browser renderTabBar places one live tab strip in a caller host", async () => {
  const app = await open("fixtures/browser-tabbar-slot.tsx", { platform: "macos", width: 1000, height: 800 });
  expect(app.count("id:external-bar >> role:tablist")).toBe(1);
  expect(app.count("id:browser-body >> role:tablist")).toBe(0);
  await app.press("role:tab[Two]");
  expect(app.accessibility("role:tab[Two]")?.selected).toBe(true);
  expect(app.texts()).toContain("two");
  expect(app.count("id:browser-bar")).toBe(1);
});
