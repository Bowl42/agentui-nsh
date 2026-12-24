// NewTab: deferred native address focus, constrained start column, actions, and separate histories.
import { test, open, expect } from "nsh/test";
test("Browser NewTab: opening focuses the empty address and preserves distinct recent histories", async () => {
  using app = await open("./fixtures/browser-new-tab.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("role:button[New tab]");
  expect(app.accessibility("role:tab[New tab]")!.selected).toBe(true);
  expect(app.value("id:browser-address")).toBe("");
  // Typing through keyboard (without targeting the input) proves initial focus.
  await app.keyboard.press("x");
  expect(app.value("id:browser-address")).toBe("x");
  await app.keyboard.press("backspace");
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("y");
  expect(app.value("id:browser-address")).toBe("y");
  expect(app.layout("id:browser-start")!.width).toBeLessThanOrEqual(784);
  await app.press("role:button[Terminal]");
  expect(app.texts()).toContain("Terminal calls: 1");
  await app.press("role:button[Sign-in page]");
  expect(app.accessibility("role:tab[Sign-in page]")!.selected).toBe(true);
  expect(app.count("role:tab[New tab]")).toBe(0);
  await app.press("role:button[Back]");
  expect(app.count("role:tab[New tab]")).toBe(1);
  await app.press("role:button[New tab]");
  expect(app.count("role:tab[New tab]")).toBe(2);
});
