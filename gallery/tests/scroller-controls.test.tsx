// Ports jump visibility, translated labels and narrow summary containment to native controls.
import { expect, open, test } from "nsh/test";
const end = "Latest message 3 queued · acme is waiting · a question needs an answer";
test("ScrollButtons and Labels jump both ways with translated visible labels", async () => {
  const app = await open("./fixtures/scroller-controls.tsx", { width: 800, height: 600 });
  await app.wait(250);
  expect(app.count("role:button[First message]")).toBe(1);
  expect(app.count(`role:button[${end}]`)).toBe(0);
  let hiddenBlocked = false;
  try {
    await app.press(`role:button[${end}]`);
  } catch {
    hiddenBlocked = true;
  }
  expect(hiddenBlocked).toBe(true);
  await app.waitFor("role:button[First message]");
  await app.press("role:button[First message]");
  await app.wait(250);
  expect(app.count("role:button[First message]")).toBe(0);
  expect(app.viewStyle(`role:button[${end}]`)!.opacity).toBe(1);
  expect(app.texts().includes("Latest message")).toBe(true);
  expect(app.viewStyle("id:viewport")!.backgroundColor).toBeTruthy();
  await app.press(`role:button[${end}]`);
  expect(app.count("role:button[First message]")).toBe(1);
});
test("SummaryOnAPhone preserves the full accessible summary within a ninety-percent narrow cap", async () => {
  const app = await open("./fixtures/scroller-controls.tsx", { width: 360, height: 600 });
  await app.waitFor("role:button[First message]");
  await app.press("role:button[First message]");
  const button = app.layout(`role:button[${end}]`)!;
  const controls = app.layout("id:controls")!;
  expect(app.accessibility(`role:button[${end}]`)?.name).toBe(end);
  expect(app.texts()).toContain("· 3 queued · acme is waiting · a question needs an answer");
  expect(app.layout("text:· 3 queued · acme is waiting · a question needs an answer")!.height).toBe(16);
  expect(button.height).toBe(28);
  expect(button.x).toBeGreaterThanOrEqual(controls.x);
  expect(button.x + button.width).toBeLessThanOrEqual(controls.x + controls.width);
  expect(button.width).toBeLessThanOrEqual(controls.width * 0.9 + 1);
});
