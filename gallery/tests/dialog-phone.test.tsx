// Source OnAPhone, WideOnAPhone and FullOnAPhone layout contracts, headless and native iOS.
import { test, expect } from "nsh/test";
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("phone default is a bottom sheet with reversed full width actions", async () => {
  const app = await openPhoneGeometry("./fixtures/dialog.tsx", {
    width: 390,
    height: 844,
    safeArea: { top: 0, right: 0, bottom: 34, left: 0 },
  });
  const { window, safe } = phoneMetrics(app);
  await app.wait(200);
  const panel = app.layout("id:dialog")!;
  expect(panel.width).toBe(window.width);
  expect(panel.height <= window.height * 0.9).toBe(true);
  expect(panel.y + panel.height).toBe(window.height);
  const save = app.layout("id:save")!;
  const cancel = app.layout("id:cancel")!;
  expect(save.y < cancel.y).toBe(true);
  expect(save.width).toBe(window.width - 32);
  expect(cancel.y + cancel.height <= window.height - safe.bottom).toBe(true);
  await app.press("id:wide");
  expect(app.layout("id:dialog")!.height).toBe(window.height);
  await app.press("id:full");
  expect(app.layout("id:dialog")!.height).toBe(window.height);
});
