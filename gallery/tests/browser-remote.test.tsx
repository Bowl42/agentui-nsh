// Remote protocol assertions for pending/frame states, geometry and modal replies.
import { test, open, expect } from "nsh/test";
import { remotePoint } from "../../src/components/browser-remote";
test("BrowserRemote coordinate mapping uses viewport pixels and rejects letterbox space", () => {
  expect(remotePoint({ x: 100, y: 130 }, 400, { width: 800, height: 480 })).toEqual({ x: 200, y: 260 });
  expect(remotePoint({ x: 100, y: 300 }, 400, { width: 800, height: 480 })).toBe(undefined);
});
test("BrowserRemote Pending and Frames: waiting status gives way to the caller surface", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser-remote");
  expect(app.count("role:progressbar[Connecting]")).toBe(1);
  await app.press("role:button[Show frame]");
  expect(app.shows("text:acme frame 1")).toBe(true);
  expect(app.count("role:progressbar[Connecting]")).toBe(0);
  await app.press("role:button[Next frame]");
  expect(app.shows("text:acme frame 2")).toBe(true);
});
test("BrowserRemote Prompt and BeforeUnload: answers stay out of pointer events", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser-remote");
  await app.press("role:button[Show frame]");
  await app.press("role:button[Clear events]");
  await app.press("role:button[Prompt]");
  expect(app.shows("text:example.com says")).toBe(true);
  await app.type("id:remote-prompt", " labs");
  await app.press("role:button[OK]");
  expect(app.texts().join(" ")).toContain('"accept":true,"text":"acme labs"');
  await app.press("role:button[Before unload]");
  await app.press("role:button[Stay]");
  expect(app.texts().join(" ")).toContain('"accept":false');
  expect(app.texts().join(" ").includes('"type":"pointer')).toBe(false);
});
test("BrowserRemote Select and SelectCancel: choose or cancel without page input", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser-remote");
  // agentui draws the page's select over a frame shown: a frame first.
  await app.press("role:button[Show frame]");
  await app.press("role:button[Select plan]");
  expect(app.accessibility("role:option[Monthly]")!.selected).toBe(true);
  expect(app.accessibility("role:option[Lifetime]")!.disabled).toBe(true);
  await app.press("role:option[Yearly]");
  expect(app.texts().join(" ")).toContain('"type":"select","values":["year"]');
  await app.press("role:button[Select plan]");
  await app.keyboard.press("escape");
  expect(app.texts().join(" ")).toContain('"type":"select-cancel"');
  expect(app.texts().join(" ").includes('"type":"pointer')).toBe(false);
});
