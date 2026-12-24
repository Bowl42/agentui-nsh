// Source AsLink and ButtonsAndLinks keep native roles and keyboard activation.
import { test, open, expect } from "nsh/test";
test("button link has a 32 point target and keyboard navigation semantics", async () => {
  const app = await open("fixtures/linked-controls.tsx", { platform: "macos" });
  expect(app.count("role:link[Documentation]")).toBe(1);
  expect(app.layout("role:link[Documentation]")!.height).toBe(32);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Opened: /docs");
});
test("bubble link and action are separate keyboard targets with their own roles", async () => {
  const app = await open("fixtures/linked-controls.tsx", { platform: "macos" });
  expect(app.count("role:link[Open thread]")).toBe(1);
  expect(app.count("role:button[Continue]")).toBe(1);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Opened: /thread");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("Actions: 1");
});
