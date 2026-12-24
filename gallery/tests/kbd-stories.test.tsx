// Keycaps are readable noninteractive hints, including icon and sample-text variants.
import { test, open, expect } from "nsh/test";
test("kbd default and basic retain compact padding and text tokens", async () => {
  const app = await open("fixtures/kbd-stories.tsx", { platform: "macos" });
  for (const [id, label] of [
    ["default", "⌘K"],
    ["basic", "Ctrl + B"],
  ]) {
    const box = app.layout(`id:${id}`)!,
      text = app.layout(`text:${label}`)!;
    expect(box.height).toBe(20);
    expect(text.x - box.x).toBe(4);
    expect(app.spanStyle(`text:${label}`).fontSize).toBe(app.spanStyle("text:Reference").fontSize);
    expect(app.spanStyle(`text:${label}`).color).toBe(app.spanStyle("text:Reference").color);
  }
});
test("kbd group spaces aligned keycaps four points apart", async () => {
  const app = await open("fixtures/kbd-stories.tsx", { platform: "macos" });
  const boxes = ["ctrl", "shift", "p"].map((id) => app.layout(`id:${id}`)!);
  for (let i = 1; i < boxes.length; i++) {
    expect(boxes[i].x - boxes[i - 1].x - boxes[i - 1].width).toBe(4);
    expect(boxes[i].y).toBe(boxes[0].y);
  }
});
test("kbd arrow keys preserve all four readable glyphs and minimum hit-independent size", async () => {
  const app = await open("fixtures/kbd-stories.tsx", { platform: "macos" });
  for (const [i, key] of ["↑", "↓", "←", "→"].entries()) {
    expect(app.texts()).toContain(key);
    expect(app.layout(`id:arrow-${i}`)!.width).toBeGreaterThanOrEqual(20);
  }
  expect(app.count("role:button")).toBe(0);
});
test("kbd icon slots reserve equal space before and after text", async () => {
  const app = await open("fixtures/kbd-stories.tsx", { platform: "macos" });
  const left = app.layout("id:left")!,
    right = app.layout("id:right")!,
    l = app.layout("text:Left")!,
    r = app.layout("text:Right")!;
  expect(l.x - left.x).toBe(20);
  expect(right.x + right.width - r.x - r.width).toBe(20);
  expect(left.height).toBe(right.height);
});
test("kbd input adornment forwards focus and does not add a tab stop", async () => {
  const app = await open("fixtures/kbd-stories.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:message")?.opacity).toBe(0.75);
  await app.press("text:⏎");
  await app.keyboard.press("a");
  expect(app.value("id:message")).toBe("a");
});
test("kbd sample text retains keycap height and readable content", async () => {
  const app = await open("fixtures/kbd-stories.tsx", { platform: "macos" });
  expect(app.texts()).toContain("File");
  expect(app.layout("id:sample")!.height).toBe(20);
  expect(app.layout("id:sample")!.width).toBeLessThan(80);
  expect(app.spanStyle("text:File").fontSize).toBe(app.spanStyle("text:Reference").fontSize);
});
