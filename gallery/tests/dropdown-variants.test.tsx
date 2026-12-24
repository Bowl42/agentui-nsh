// Source dropdown width, description layout, keyboard destructive action and side stories.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
const fixture = "fixtures/dropdown-variants.tsx";
test("dropdown width fits long rows and is at least its wide trigger", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  await app.press("id:more");
  expect(app.layout("role:menu")!.width).toBeGreaterThan(128);
  for (const name of ["Open in the system browser", "Copy link"])
    expect(app.layout(`role:menuitem[${name}]`)!.height).toBe(32);
  await app.keyboard.press("escape");
  await app.press("id:wide");
  expect(app.layout("role:menu")!.width).toBe(app.layout("id:wide")!.width);
});
test("dropdown descriptions name their rows and align below labels past icons", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  await app.press("id:descriptions");
  for (const [label, description] of [
    ["Search messages", "Every conversation's messages, not just their titles"],
    ["Search files", "By file name, in this project"],
  ]) {
    expect(app.accessibility(`role:menuitem[${label}]`)?.description).toBe(description);
    const title = app.layout(`text:${label}`)!,
      detail = app.layout(`text:${description}`)!;
    expect(detail.x).toBe(title.x);
    expect(detail.y).toBeGreaterThanOrEqual(title.y + title.height);
    expect(app.spanStyle(`text:${description}`).color).not.toBe(app.spanStyle(`text:${label}`).color);
  }
  expect(app.accessibility("role:menuitem[Search the web]")?.description).toBe(undefined);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Result: messages");
});
test("destructive menu item keeps error ink when reached by keyboard", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  await app.press("id:actions");
  for (let i = 0; i < 4; i++) await app.keyboard.press("down");
  expect(app.spanStyle("text:Delete").color).not.toBe(app.spanStyle("text:Rename").color);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Result: deleted");
  expect(app.count("role:menu")).toBe(0);
});
test("dropdown sides position beside their trigger without leaving the window", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  for (const side of ["top", "bottom", "left", "right"]) {
    await app.press(`id:side-${side}`);
    const menu = app.layout("role:menu")!,
      trigger = app.layout(`id:side-${side}`)!;
    expect(menu.x).toBeGreaterThanOrEqual(0);
    expect(menu.y).toBeGreaterThanOrEqual(0);
    expect(menu.x + menu.width).toBeLessThanOrEqual(900);
    expect(menu.y + menu.height).toBeLessThanOrEqual(700);
    if (side === "top") expect(menu.y + menu.height).toBeLessThanOrEqual(trigger.y);
    if (side === "bottom") expect(menu.y).toBeGreaterThanOrEqual(trigger.y + trigger.height);
    await app.keyboard.press("escape");
  }
});
test("phone menu shows its title hides shortcuts and uses touch rows", async () => {
  const app = await openPhone(fixture, { width: 390, height: 844, reducedMotion: true });
  if (!app) return;
  await app.press("id:actions");
  expect(app.texts()).toContain("Release notes.md");
  expect(app.texts()).not.toContain("⌘R");
  for (const name of ["Rename", "Share", "Archive", "Delete"])
    expect(app.layout(`role:menuitem[${name}]`)!.height).toBe(44);
  await app.press("role:menuitem[Delete]");
  expect(app.texts()).toContain("Result: deleted");
});
