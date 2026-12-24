// Opt-in browser titlebar cards retain native tab selection; the default line strip stays unchanged.
import { test, open, expect } from "nsh/test";
test("Browser titlebar appearance fills its host and divides only adjacent bare tabs", async () => {
  const app = await open("fixtures/browser-titlebar-appearance.tsx", { platform: "macos", width: 1000, height: 800 });
  expect(app.layout("id:browser-bar")!.height).toBe(52);
  expect(app.layout("role:tab[One]")!.height).toBe(52);
  expect(
    app.viewStyle("id:browser-tab:one")!.backgroundColor === app.viewStyle("id:browser-tab:two")!.backgroundColor,
  ).toBe(false);
  expect(app.count("id:browser-tab-divider:one")).toBe(0);
  expect(app.layout("id:browser-tab-divider:two")!.width).toBe(1);
  expect(app.count("role:button[Close Two]")).toBe(1);
  await app.press("role:tab[Two]");
  expect(app.accessibility("role:tab[Two]")?.selected).toBe(true);
  expect(app.count("id:browser-tab-divider:two")).toBe(0);
  expect(app.count("id:browser-tab-divider:one")).toBe(0);
  await app.press("role:tab[Three]");
  expect(app.count("id:browser-tab-divider:one")).toBe(1);
  await app.press("role:button[Close Two]");
  expect(app.count("role:tab[Two]")).toBe(0);
});
// Note: agentui's default line tab bar (`data-slot="browser-bar"`) is `h-12` (48pt on desktop),
// matching the app header; the frozen TSX library previously used a 33pt strip.
test("Browser default line appearance retains its 48 point strip and selection", async () => {
  const app = await open("fixtures/browser-tabbar-slot.tsx", { platform: "macos", width: 1000, height: 800 });
  expect(app.layout("id:browser-bar")!.height).toBe(48);
  expect(app.count("id:browser-tab-divider:one")).toBe(0);
  await app.press("role:tab[Two]");
  expect(app.accessibility("role:tab[Two]")?.selected).toBe(true);
  expect(app.layout("id:browser-bar")!.height).toBe(48);
});
