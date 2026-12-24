// Ready and startup states keep native button semantics and the source corner indicator.
import { test, open, expect } from "nsh/test";
const start = (reducedMotion = false) =>
  open("./fixtures/composer-microphone.tsx", { platform: "macos", width: 640, height: 720, reducedMotion });
test("Ready describes the open microphone and places its dot past the glyph", async () => {
  const app = await start();
  await app.press("Keep microphone ready");
  expect(app.accessibility("id:composer:microphone")?.description).toBe("Microphone ready");
  const glyph = app.layout("id:composer:microphone:glyph")!;
  const dot = app.layout("id:composer:microphone:ready")!;
  expect(dot.y + dot.height - glyph.y).toBe(4);
  expect(dot.x + dot.width - glyph.x - glyph.width).toBe(4);
});
test("NotReady removes the indicator and ready description", async () => {
  const app = await start();
  expect(app.shows("id:composer:microphone:ready")).toBe(false);
  expect(app.accessibility("id:composer:microphone")?.description ?? "").toBe("");
  await app.press("Keep microphone ready");
  await app.press("Keep microphone ready");
  expect(app.shows("id:composer:microphone:ready")).toBe(false);
});
test("Starting is busy with a spinner before the recording even with reduced motion", async () => {
  const app = await start(true);
  await app.press("Keep microphone ready");
  await app.press("label:Voice input");
  await app.waitFor("role:progressbar");
  expect(app.accessibility("id:composer:microphone")?.busy).toBe(true);
  expect(app.accessibility("id:composer:microphone")?.description).toBe("Starting the microphone");
  expect(app.shows("id:composer:microphone:ready")).toBe(false);
  await app.press("Microphone opened");
  await app.waitFor("id:composer:recording");
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.value("id:composer:editor") === "check acme");
});
test("Inputs refreshes devices on open and remembers the chosen microphone", async () => {
  const app = await start();
  await app.press("List microphones");
  const mic = app.layout("id:composer:microphone")!;
  const chooser = app.layout("id:composer:inputs")!;
  expect(chooser.width).toBe(24);
  expect(chooser.height).toBe(mic.height);
  expect(chooser.x - mic.x - mic.width).toBe(0);
  await app.press("Choose microphone");
  await app.waitFor("role:menuitemradio[System default]");
  expect(app.texts()).toContain("Opened: 1");
  expect(app.accessibility("role:menuitemradio[System default]")?.checked).toBe("true");
  await app.press("role:menuitemradio[USB headset]");
  await app.waitFor("Input: usb");
  await app.press("Choose microphone");
  expect(app.accessibility("role:menuitemradio[USB headset]")?.checked).toBe("true");
  expect(app.texts()).toContain("Opened: 2");
  await app.keyboard.press("escape");
  await app.press("Voice input");
  await app.press("Microphone opened");
  await app.waitFor("Done");
  expect(app.shows("id:composer:inputs")).toBe(false);
  await app.press("Cancel recording");
  expect(app.shows("id:composer:inputs")).toBe(true);
});
test("InputsUnnamed numbers unnamed devices and falls back for an unplugged selection", async () => {
  const app = await start();
  await app.press("Unnamed microphones");
  await app.press("Choose microphone");
  await app.waitFor("role:menuitemradio[Microphone 2]");
  expect(app.count("role:menuitemradio")).toBe(3);
  expect(app.shows("Microphone 1")).toBe(true);
  expect(app.accessibility("role:menuitemradio[System default]")?.checked).toBe("true");
});
test("InputsWhileStarting disables device changes until startup completes", async () => {
  const app = await start();
  await app.press("List microphones");
  await app.press("Voice input");
  await app.waitFor("Starting…");
  expect(app.enabled("id:composer:inputs")).toBe(false);
  await app.press("Cancel recording");
  expect(app.enabled("id:composer:inputs")).toBe(true);
});
test("InputsKeyboard chooses the last device and restores keyboard activation", async () => {
  const app = await start();
  await app.press("List microphones");
  await app.press("Choose microphone");
  await app.press("role:menuitemradio[Built-in microphone]");
  await app.keyboard.press("enter");
  await app.waitFor("role:menuitemradio[Built-in microphone]");
  expect(app.accessibility("role:menuitemradio[Built-in microphone]")?.checked).toBe("true");
  await app.keyboard.press("end");
  await app.keyboard.press("enter");
  await app.waitFor("Input: loopback");
  await app.keyboard.press("down");
  await app.waitFor("role:menuitemradio[Loopback audio]");
  expect(app.accessibility("role:menuitemradio[Loopback audio]")?.checked).toBe("true");
  await app.keyboard.press("escape");
  await app.keyboard.press("enter");
  await app.waitFor("role:menuitemradio[Loopback audio]");
});
test("Limit counts down and finishes into the draft with typing focus", async () => {
  const app = await start();
  await app.type("id:composer:editor", "Please");
  await app.press("Almost at limit");
  await app.press("Voice input");
  await app.press("Microphone opened");
  await app.waitFor("7s left");
  await app.press("Reach limit");
  await app.waitUntil(() => app.value("id:composer:editor") === "Please check acme");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("Please check acmex");
});
