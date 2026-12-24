// Source CloseTabs play keeps adjacent active tabs and removes the empty tab bar.
import { test, open, expect } from "nsh/test";
test("Browser CloseTabs: Delete selects the next tab and closing the last removes the bar", async () => {
  using app = await open("./fixtures/browser-close.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("role:tab[Changes]");
  // Native Tab gains keyboard focus by traversal, not a pointer press on macOS.
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("delete");
  expect(app.count("role:tab")).toBe(2);
  expect(app.accessibility("role:tab[Terminal]")!.selected).toBe(true);
  await app.press("role:button[Close Terminal]");
  expect(app.accessibility("role:tab[Code]")!.selected).toBe(true);
  await app.press("role:button[Close Code]");
  expect(app.count("role:tablist")).toBe(0);
  expect(app.count("id:browser-bar")).toBe(0);
  expect(app.texts()).toContain("Nothing open");
});
