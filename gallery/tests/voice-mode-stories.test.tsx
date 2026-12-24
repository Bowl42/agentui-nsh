// Source native orb, mute, captions and bar contracts.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/voice-mode-stories.tsx", { platform: "macos", width: 800, height: 640 });
test("Listening shows a 192 point orb over named captions", async () => {
  const app = await start();
  expect(app.texts()).toContain("Listening");
  expect(app.layout("id:voice-panel:orb")!.width).toBe(192);
  expect(app.shows("label:Captions")).toBe(true);
  expect(app.texts()).toContain("Latest line");
});
test("Muted toggles its native checked state and status", async () => {
  const app = await start();
  await app.press("label:Mute");
  await app.waitFor("Muted");
  // agentui's aria-pressed is the button's pressed state (crate::press: nsh-base's toggle).
  expect(app.accessibility("label:Mute")?.pressed).toBe("true");
  await app.press("label:Mute");
  await app.waitFor("Listening");
  expect(app.accessibility("label:Mute")?.pressed).toBe("false");
});
test("Speaking orb interrupts and End calls the application", async () => {
  const app = await start();
  await app.press("speaking");
  expect(app.layout("label:Interrupt")!.width).toBe(192);
  await app.press("label:Interrupt");
  await app.waitFor("Interrupted: 1");
  await app.press("label:End voice mode");
  await app.waitFor("Ended: 1");
});
test("Bar is 56 points and retains only the latest caption", async () => {
  const app = await start();
  await app.press("Toggle bar");
  expect(app.layout("id:voice-panel")!.height).toBe(56);
  expect(app.texts()).toContain("Latest line");
  expect(app.shows("First line")).toBe(false);
  expect(app.layout("label:Captions")!.height <= 20).toBe(true);
});
