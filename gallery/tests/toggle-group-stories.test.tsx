// Agentui ToggleGroup plays: multiple selection, roving focus, vertical arrows and controlled values.
import { test, open, expect } from "nsh/test";
test("toggle group has one tab stop and wraps arrows without losing multiple selection", async () => {
  const app = await open("fixtures/toggle-group-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 8 && app.viewStyle("id:Bold")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:Bold")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.keyboard.press("right");
  expect(app.viewStyle("id:Italic")?.opacity).toBe(0.75);
  await app.keyboard.press("space");
  expect(app.accessibility("id:Bold")?.pressed).toBe("true");
  expect(app.accessibility("id:Italic")?.pressed).toBe("true");
  await app.keyboard.press("end");
  expect(app.viewStyle("id:Underline")?.opacity).toBe(0.75);
  await app.keyboard.press("right");
  expect(app.viewStyle("id:Bold")?.opacity).toBe(0.75);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:vertical-Bold")?.opacity).toBe(0.75);
});
test("vertical toggle group moves focus with Down and Up", async () => {
  const app = await open("fixtures/toggle-group-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 8 && app.viewStyle("id:vertical-Bold")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  await app.keyboard.press("down");
  expect(app.viewStyle("id:vertical-Italic")?.opacity).toBe(0.75);
  await app.keyboard.press("space");
  expect(app.accessibility("id:vertical-Italic")?.pressed).toBe("true");
  await app.keyboard.press("up");
  expect(app.viewStyle("id:vertical-Bold")?.opacity).toBe(0.75);
});
test("sort group keeps exactly one value while arrows only move focus", async () => {
  const app = await open("fixtures/toggle-group-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 8 && app.viewStyle("id:Newest")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.viewStyle("id:Oldest")?.opacity).toBe(0.75);
  expect(app.accessibility("id:Newest")?.pressed).toBe("true");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:Newest")?.pressed).toBe("false");
  expect(app.accessibility("id:Oldest")?.pressed).toBe("true");
});
test("font weight selection updates sample and cannot deselect the current weight", async () => {
  const app = await open("fixtures/toggle-group-stories.tsx", { platform: "macos" });
  await app.press("id:weight-Bold");
  expect(app.texts()).toContain("font-bold");
  expect(app.accessibility("id:weight-Normal")?.pressed).toBe("false");
  await app.press("id:weight-Bold");
  expect(app.accessibility("id:weight-Bold")?.pressed).toBe("true");
  expect(app.texts()).toContain("font-bold");
});
test("grouped toggle sizes use 28 32 and 36 point controls", async () => {
  const app = await open("fixtures/toggle-group-stories.tsx", { platform: "macos" });
  for (const [size, height] of [
    ["sm", 28],
    ["default", 32],
    ["lg", 36],
  ] as const)
    expect(app.layout(`id:size-${size}`)?.height).toBe(height);
});
