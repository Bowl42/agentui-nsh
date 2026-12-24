// Source multi-slide sizes and vertical orientation are measured and navigated natively.
import { test, open, expect } from "nsh/test";
for (const [id, fraction] of [
  ["half", 2],
  ["third", 3],
] as const)
  test(`carousel ${id} slides retain their fraction and advance one index`, async () => {
    const app = await open("fixtures/carousel-variants.tsx", { platform: "macos", reducedMotion: true });
    expect(Math.abs(app.layout(`id:${id}:0`)!.width - app.layout(`id:${id}:viewport`)!.width / fraction)).toBeLessThan(
      1,
    );
    await app.press(`id:${id} >> role:button[Next slide]`);
    expect(app.texts()).toContain(`${id}: 1`);
    await app.press(`id:${id} >> role:button[Previous slide]`);
    expect(app.texts()).toContain(`${id}: 0`);
  });
test("vertical carousel uses half-height slides and Up Down navigation", async () => {
  const app = await open("fixtures/carousel-variants.tsx", { platform: "macos", reducedMotion: true });
  const first = app.layout("id:vertical:0")!,
    second = app.layout("id:vertical:1")!;
  expect(second.y).toBeGreaterThan(first.y);
  expect(second.x).toBe(first.x);
  expect(first.height).toBe(app.layout("id:vertical:viewport")!.height / 2);
  await app.press("id:vertical >> role:button[Next slide]");
  expect(app.texts()).toContain("vertical: 1");
  for (let i = 0; i < 20 && app.viewStyle("id:vertical")?.opacity !== 0.75; i++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:vertical")?.opacity).toBe(0.75);
  await app.keyboard.press("down");
  expect(app.texts()).toContain("vertical: 2");
  await app.keyboard.press("up");
  expect(app.texts()).toContain("vertical: 1");
});
