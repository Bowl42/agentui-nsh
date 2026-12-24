// Source WithIcons, Nested, WithSeparator and Vertical layouts and native keyboard behavior.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/button-group-joins.tsx";
test("joined icon buttons retain named 32 point targets and distinct actions", async () => {
  const app = await open(fixture, { platform: "macos" });
  let right: number | undefined;
  for (const [name, action] of [
    ["Flip horizontally", "Horizontal"],
    ["Flip vertically", "Vertical"],
    ["Rotate", "Rotate"],
  ]) {
    const b = app.layout(`role:button[${name}]`)!;
    expect(b.width).toBe(32);
    expect(b.height).toBe(32);
    if (right !== undefined) expect(b.x).toBe(right);
    right = b.x + b.width;
    await app.press(`role:button[${name}]`);
    expect(app.texts()).toContain(`Action: ${action}`);
  }
});
test("nested button groups keep an eight point gap and independent editor actions", async () => {
  const app = await open(fixture, { platform: "macos" });
  const a = app.layout("role:group[Attach]")!,
    b = app.layout("role:group[Editor]")!;
  expect(b.x - a.x - a.width).toBe(8);
  await app.type("label:Message", "hello");
  expect(app.value("label:Message")).toBe("hello");
  expect(app.count("id:editor >> role:button[Voice mode]")).toBe(1);
  expect(app.count("role:button[Attach file] >> role:button")).toBe(0);
});
test("button group separator is inset and skipped by keyboard focus", async () => {
  const app = await open(fixture, { platform: "macos" });
  const line = app.layout("id:divider")!,
    copy = app.layout("role:button[Copy]")!,
    paste = app.layout("role:button[Paste]")!;
  expect(line.width).toBe(1);
  // agentui's separator is inset by a point (`data-vertical:my-px`); the TSX library's by 4: agentui wins.
  expect(line.height).toBe(copy.height - 2);
  expect(line.y).toBe(copy.y + 1);
  expect(line.x).toBe(copy.x + copy.width);
  expect(paste.x).toBe(line.x + 1);
  for (let i = 0; i < 15 && app.viewStyle("role:button[Copy]")?.opacity !== 0.75; i++) await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Copy]")?.opacity).toBe(0.75);
  await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Paste]")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action: Paste");
});
test("vertical joined buttons meet edge to edge and follow keyboard order", async () => {
  const app = await open(fixture, { platform: "macos" });
  const a = app.layout("role:button[Zoom in]")!,
    b = app.layout("role:button[Zoom out]")!;
  expect(b.y).toBe(a.y + a.height);
  expect(b.x).toBe(a.x);
  expect(b.width).toBe(32);
  for (let i = 0; i < 15 && app.viewStyle("role:button[Zoom in]")?.opacity !== 0.75; i++)
    await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Zoom in]")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action: Zoom in");
  await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Zoom out]")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action: Zoom out");
});
