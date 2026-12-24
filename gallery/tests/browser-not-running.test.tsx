// NotRunning: caller start action, focused address, and recent navigation with back restoration.
// Note: agentui's BrowserWebTools omits "Point at an element" when `onPickElement` is not provided
// (the frozen TSX library previously rendered it disabled unconditionally).
import { test, open, expect } from "nsh/test";
test("BrowserWeb NotRunning: another address takes focus and recent pages preserve back history", async () => {
  using app = await open("./fixtures/browser-not-running.tsx", { platform: "macos", width: 800, height: 700 });
  expect(app.texts()).toContain("Nothing is running on example.com");
  expect(app.count("role:image[Not running]")).toBe(1);
  expect(app.count("role:button[Run pnpm dev]")).toBe(1);
  expect(app.count("role:button[Point at an element]")).toBe(0);
  await app.press("role:button[Open another address]");
  await app.keyboard.press("x");
  expect(app.value("id:browser-address")).toBe("x");
  await app.press("role:region[Recent] >> role:button[example.com/docs · 1d]");
  expect(app.value("id:browser-address")).toBe("https://example.com/docs");
  await app.press("role:button[Back]");
  expect(app.value("id:browser-address")).toBe("https://example.com/");
  await app.press("role:region[Recent] >> role:button[example.com:8443 · Preview]");
  expect(app.value("id:browser-address")).toBe("https://example.com:8443/");
});
