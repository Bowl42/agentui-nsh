// Phone source event geometry and the divider action's expanded finger target.
import { test, expect } from "nsh/test";
import { openPhoneGeometry } from "./phone-geometry";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("MonitorPhone keeps its source accessible in a centered 36pt pill", async () => {
  using app = await openPhoneGeometry("fixtures/event-divider.tsx", { width: 390, height: 844 });
  const pill = app.layout("id:monitor")!,
    icon = app.layout("id:monitor:icon")!,
    column = app.layout("id:column")!;
  expect(pill.height).toBe(36);
  expect(icon.width).toBe(16);
  expect(icon.x).toBe(column.x);
  expect(Math.abs(icon.y + icon.height / 2 - pill.y - pill.height / 2)).toBeLessThan(1);
  expect(app.count("id:monitor >> text:Monitor")).toBe(0);
  expect(app.accessibility("id:monitor")?.name).toBe("Monitor Acme progress 14:32");
  expect(app.spanStyle("text:Acme progress").fontSize).toBe(15);
  const time = app.layout("id:monitor >> text:14:32")!;
  expect(Math.abs(time.y + time.height / 2 - pill.y - pill.height / 2)).toBeLessThan(1);
});
iosTest("Default divider action accepts taps above and below its text for a 40pt target", async () => {
  using app = await openPhoneGeometry("fixtures/event-divider.tsx", { width: 390, height: 844 });
  const action = app.layout("id:summary")!;
  await app.press("id:summary", { position: { x: action.width / 2, y: action.height / 2 - 19 } });
  expect(app.texts()).toContain("Opened 1");
  await app.press("id:summary", { position: { x: action.width / 2, y: action.height / 2 + 19 } });
  expect(app.texts()).toContain("Opened 2");
});
