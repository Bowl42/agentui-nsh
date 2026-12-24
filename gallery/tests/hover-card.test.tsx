// Source HoverCard Sides and InDialog hover interactions, plus physical placement.
import { test, open, expect } from "nsh/test";
test("hover cards open on each side and close after pointer leaves", async () => {
  const app = await open("./fixtures/hover-card-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  for (const side of ["top", "bottom", "left", "right"]) {
    await app.hover(`id:trigger:${side}`);
    await app.wait(350);
    const trigger = app.layout(`id:trigger:${side}`)!,
      text = app.layout(`text:Preview ${side}`)!;
    expect(!!text).toBe(true);
    if (side === "top") expect(text.y + text.height <= trigger.y).toBe(true);
    if (side === "bottom") expect(text.y >= trigger.y + trigger.height).toBe(true);
    if (side === "left") expect(text.x + text.width <= trigger.x).toBe(true);
    if (side === "right") expect(text.x >= trigger.x + trigger.width).toBe(true);
    await app.hover("id:outside");
    await app.wait(350);
    expect(app.count(`text:Preview ${side}`)).toBe(0);
  }
});
test("hover card preview inside a dialog preserves the dialog", async () => {
  const app = await open("./fixtures/hover-card-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.press("id:dialog-trigger");
  await app.wait(200);
  await app.hover("id:member");
  await app.wait(350);
  expect(app.count("text:Owner of this workspace.")).toBe(1);
  expect(app.count("role:dialog[Share chat]")).toBe(1);
  await app.press("role:button[Close]");
  await app.wait(300);
  expect(app.count("text:Owner of this workspace.")).toBe(0);
  expect(app.count("role:dialog[Share chat]")).toBe(0);
});

test("Default opens hover preview from keyboard focus and closes on Escape", async () => {
  using app = await open("fixtures/hover-card-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.keyboard.press("tab");
  await app.waitFor("text:Preview top");
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("text:Preview top") === 0);
});
