// Phone overlay fills the window, removes the thumbnail rail and reserves the home-indicator dock.
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { test, expect } from "nsh/test";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("ViewerOverlay Phone: full-window bounds and safe dock retain sibling navigation", async () => {
  using app = await openPhoneGeometry("./fixtures/overlay-layout.tsx", { width: 390, height: 844 });
  const { window, safe } = phoneMetrics(app);
  await app.press("role:button[Open]");
  const dialog = app.layout("role:dialog[Image]")!;
  expect([dialog.x, dialog.y, dialog.width, dialog.height]).toEqual([0, 0, window.width, window.height]);
  expect(app.count("id:viewer-overlay-items-top")).toBe(0);
  const dock = app.layout("id:viewer-overlay-dock")!,
    message = app.layout("id:message")!;
  expect(dock.y + dock.height).toBe(window.height);
  expect(dock.y + dock.height - message.y - message.height).toBe(Math.max(12, safe.bottom));
  // agentui (`src/components/viewer-overlay.tsx:38`, af666c4): default next button label is "Next image".
  await app.press("role:button[Next image]");
  expect(app.count("role:dialog[Second]")).toBe(1);
});
