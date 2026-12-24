// Source overlay keyboard and side-panel stories through the native dialog.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/viewer-overlay-stories.tsx";
test("ViewerOverlay Keys: stage arrows stop at bounds and composer arrows preserve selection", async () => {
  using app = await open(fixture, { width: 900, height: 700, platform: "macos" });
  await app.press("role:button[Open preview]");
  await app.wait(300);
  // agentui's stage takes no press: the overlay has the focus from its opening (`initialFocus`).
  await app.keyboard.press("right");
  expect(app.count("role:dialog[usage.csv]")).toBe(1);
  await app.keyboard.press("left");
  await app.keyboard.press("left");
  expect(app.count("role:dialog[app.ts]")).toBe(1);
  await app.type("id:overlay-message", "Is it sharp?");
  await app.keyboard.press("left");
  await app.keyboard.press("right");
  expect(app.count("role:dialog[app.ts]")).toBe(1);
  await app.keyboard.press("enter");
  await app.keyboard.press("escape");
  expect(app.count("role:dialog")).toBe(0);
  expect(app.texts()).toContain("Message submitted");
});
test("ViewerOverlay OpenInPanel: receives current selection and closes the overlay", async () => {
  using app = await open(fixture, { width: 900, height: 700, platform: "macos" });
  await app.press("role:button[Open preview]");
  // agentui's labels ("Next image", "Open in side panel"): the gallery's overlay is the Rust port.
  await app.press("role:button[Next image]");
  await app.press("role:button[Open in side panel]");
  expect(app.count("role:dialog")).toBe(0);
  expect(app.texts()).toContain("Panel second");
});
