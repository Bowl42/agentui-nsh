// Toggle story variants preserve keyboard independence and button alignment.
import { test, open, expect } from "nsh/test";
test("outline toggles change independently by keyboard", async () => {
  const app = await open("fixtures/toggle-variants.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:italic")?.pressed).toBe("true");
  expect(app.accessibility("id:bold")?.pressed).toBe("false");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility("id:bold")?.pressed).toBe("true");
  expect(app.accessibility("id:italic")?.pressed).toBe("true");
});
test("toggle sizes follow the desktop control scale", async () => {
  const app = await open("fixtures/toggle-variants.tsx", { platform: "macos" });
  for (const [size, height] of [
    ["sm", 28],
    ["default", 32],
    ["lg", 36],
  ] as const)
    expect(app.layout(`id:toggle-${size}`)!.height).toBe(height);
});
test("toggles align with neighboring buttons at every size", async () => {
  const app = await open("fixtures/toggle-variants.tsx", { platform: "macos" });
  for (const size of ["sm", "default", "lg"]) {
    const b = app.layout(`id:button-${size}`)!,
      t = app.layout(`id:toggle-${size}`)!;
    expect(t.height).toBe(b.height);
    expect(t.y).toBe(b.y);
    expect(t.x - b.x - b.width).toBe(8);
  }
});
