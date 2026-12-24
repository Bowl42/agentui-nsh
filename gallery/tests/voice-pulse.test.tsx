// Source thinking/connecting pulse only the disc; reduced motion keeps the orb steady.
import { open, test, expect } from "nsh/test";
for (const state of ["thinking", "connecting"]) {
  test(`${state} pulses its disc without exposing Interrupt`, async () => {
    const app = await open("./fixtures/voice-mode-stories.tsx", {
      platform: "macos",
      width: 800,
      height: 640,
      clock: {},
    });
    await app.press(state);
    expect(app.shows(state === "thinking" ? "Thinking" : "Connecting…")).toBe(true);
    expect(app.shows("label:Interrupt")).toBe(false);
    const before = app.layout("id:voice-panel:orb:disc");
    await app.clock!.runFor(1000);
    expect(app.layout("id:voice-panel:orb:disc")).toEqual(before);
  });
  test(`${state} stays still with reduced motion`, async () => {
    const app = await open("./fixtures/voice-mode-stories.tsx", {
      platform: "macos",
      width: 800,
      height: 640,
      reducedMotion: true,
      clock: {},
    });
    await app.press(state);
    const before = app.viewStyle("id:voice-panel:orb:disc")?.opacity ?? 1;
    await app.clock!.runFor(1000);
    expect(app.viewStyle("id:voice-panel:orb:disc")?.opacity ?? 1).toBe(before);
  });
}
