// Ports Sheet WithForm, NoCloseButton, CloseLabel and Sides play functions.
import { test, open, expect } from "nsh/test";
test("sheet form focuses its input and restores the trigger after Close", async () => {
  const app = await open("./fixtures/overlay-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  for (let n = 0; n < 4 && app.viewStyle("id:sheet-trigger")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:sheet-trigger")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.wait(500);
  expect(app.viewStyle("id:sheet-input")?.opacity).toBe(0.75);
  await app.press("role:button[Close]");
  await app.wait(1000);
  expect(app.count("role:dialog[Settings]")).toBe(0);
  expect(app.viewStyle("id:sheet-trigger")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.count("role:dialog[Settings]")).toBe(1);
});
test("sheet can hide its close button", async () => {
  const app = await open("./fixtures/overlay-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:hidden-trigger");
  await app.wait(500);
  expect(app.count("role:button[Close]")).toBe(0);
});

test("sheet close label is customizable", async () => {
  const app = await open("./fixtures/overlay-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:label-trigger");
  await app.wait(500);
  await app.press("role:button[Close settings]");
  await app.wait(1000);
  expect(app.count("role:dialog[Settings]")).toBe(0);
});
test("sheet opens at every edge and Close dismisses each", async () => {
  const app = await open("./fixtures/overlay-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  for (const side of ["top", "bottom", "left", "right"]) {
    await app.press(`id:edge:${side}`);
    await app.wait(500);
    const content = app.layout("id:sheet-content")!;
    // agentui: the content comes under SheetHeader (its 1rem padding and title) and the panel's gap.
    if (side === "top") expect(content.y < 100).toBe(true);
    if (side === "bottom") expect(content.y > 400).toBe(true);
    if (side === "left") expect(content.x < 40).toBe(true);
    if (side === "right") expect(content.x > 550).toBe(true);
    await app.press("role:button[Close]");
    await app.wait(1000);
    expect(app.count("role:dialog[Settings]")).toBe(0);
  }
});

test("Escape dismisses a sheet from its focused input", async () => {
  const app = await open("./fixtures/overlay-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  for (let n = 0; n < 4 && app.viewStyle("id:sheet-trigger")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.wait(500);
  expect(app.viewStyle("id:sheet-input")?.opacity).toBe(0.75);
  await app.keyboard.press("escape");
  await app.wait(500);
  expect(app.count("role:dialog[Settings]")).toBe(0);
  expect(app.viewStyle("id:sheet-trigger")?.opacity).toBe(0.75);
});

test("Escape dismisses a nested popover before its sheet", async () => {
  const app = await open("./fixtures/overlay-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:sheet-trigger");
  await app.wait(500);
  await app.press("id:inside-sheet");
  expect(app.count("id:inner-action")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(500);
  expect(app.count("id:inner-action")).toBe(0);
  expect(app.count("role:dialog[Settings]")).toBe(1);
});
