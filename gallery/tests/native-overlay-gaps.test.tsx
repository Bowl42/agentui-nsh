// Executable desired behavior, skipped until nsh/base routes these keys correctly.
import { test, open, expect } from "nsh/test";
test("native submenu pointer selection establishes the gap fixture", async () => {
  const app = await open("./fixtures/native-overlay-gaps.tsx", { platform: "macos" });
  await app.press("id:menu");
  await app.press("role:menuitem[More]");
  await app.press("id:child");
  expect(app.texts()).toContain("Child selected");
});
// Right reveals Child but does not focus it. Even an explicit ref.focus() does
// not make Enter select it. Reproduced headless and macOS with unstyled base controls.
test.skip("native submenu Right focuses its child and Enter selects", async () => {
  const app = await open("./fixtures/native-overlay-gaps.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.keyboard.press("right");
  expect(app.viewStyle("id:child")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Child selected");
});
// Input consumes Escape without Sheet receiving onCancel. A window key binding
// can force closure, but has no overlay scope to preserve nested modal ownership.
test.skip("native Sheet Escape dismisses with a focused Input", async () => {
  const app = await open("./fixtures/native-overlay-gaps.tsx", { platform: "macos" });
  await app.press("id:sheet");
  await app.wait(500);
  expect(app.viewStyle("id:input")?.opacity).toBe(0.75);
  await app.keyboard.press("escape");
  await app.wait(500);
  expect(app.count("id:input")).toBe(0);
});
