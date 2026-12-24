// Source controlled dismissal and native full-row switch behavior.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/usage-meter-stories.tsx", { platform: "macos", width: 640, height: 640 });
test("BreakdownControlled compacts and closes with the updated value", async () => {
  const app = await start();
  await app.press("id:controlled");
  await app.waitFor("Compact");
  await app.press("Compact");
  await app.waitFor("label:Tokens: 12k of 200k");
  await app.waitUntil(() => !app.shows("Compact"));
});
test("BreakdownActions toggles from its words and calls enabled actions", async () => {
  const app = await start();
  await app.press("id:actions");
  await app.waitFor("role:switch");
  expect(app.accessibility("role:switch")?.checked).toBe("true");
  await app.press("text:Compact automatically");
  expect(app.accessibility("role:switch")?.checked === "true").toBe(false);
  await app.press("label:Compact older messages /compact");
  await app.waitFor("Actions: 1");
  expect(app.enabled("Retry")).toBe(false);
  expect(app.layout("label:Compact older messages /compact")!.height).toBe(32);
  const action = app.layout("label:Compact older messages /compact")!;
  const shortcut = app.layout("text:/compact")!;
  const row = app.layout("text:Messages")!;
  expect(Math.abs(app.layout("text:Compact older messages")!.x - row.x)).toBeLessThanOrEqual(1);
  expect(shortcut.y >= action.y && shortcut.y + shortcut.height <= action.y + action.height).toBe(true);
  // agentui's popover is 304 points (`w-76`) and the actions' line reaches its edges (the TSX
  // library's popup was 288).
  expect(app.layout("id:actions:actions")!.width).toBe(304);
});
