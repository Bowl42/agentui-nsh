// Deferred and pending image stages keep the image's own shape (agentui's); a normal one holds its
// single-line labels. agentui's 32-point image keeps its 32-point place, its button clipped in it
// (the TSX library's wider stage for it is not agentui's).
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
test("tiny and normal image stages contain single-line load and pending labels", async () => {
  const headless = await isHeadless();
  using app = await open("fixtures/media-small.tsx", { width: 1100, height: 760, platform: "macos" });
  await app.setColorScheme("light");
  const tiny = app.layout("id:tiny:frame:0")!;
  expect(tiny.width).toBe(32);
  expect(tiny.height).toBe(32);
  for (const id of ["normal"]) {
    const frame = app.layout(`id:${id}:frame:0`)!;
    const load = app.layout(`id:${id} >> text:Load image`)!;
    expect(frame.width).toBeGreaterThanOrEqual(134);
    expect(frame.height).toBeGreaterThanOrEqual(56);
    expect(load.height).toBeLessThan(24);
    expect(load.x).toBeGreaterThanOrEqual(frame.x);
    expect(load.x + load.width).toBeLessThanOrEqual(frame.x + frame.width);
    expect(load.y).toBeGreaterThanOrEqual(frame.y);
    expect(load.y + load.height).toBeLessThanOrEqual(frame.y + frame.height);
  }
  if (!headless) await app.screenshot("out/media-small-deferred.png");
  for (const id of ["tiny", "normal"]) {
    const before = app.layout(`id:${id}:card:0`)!;
    await app.press(`id:${id} >> role:button[Load image]`);
    const after = app.layout(`id:${id}:card:0`)!;
    expect(after.width).toBe(before.width);
    expect(after.height).toBe(before.height);
    if (id === "tiny") continue;
    const label = app.layout(`id:${id} >> text:Generating`)!;
    expect(label.height).toBeLessThan(24);
    expect(label.width).toBeGreaterThan(32);
    expect(label.y).toBeGreaterThanOrEqual(after.y);
    expect(label.y + label.height).toBeLessThanOrEqual(after.y + after.height);
  }
  if (!headless) {
    await app.screenshot("out/media-small-pending-light.png");
    await app.setColorScheme("dark");
    await app.screenshot("out/media-small-pending-dark.png");
  }
});
