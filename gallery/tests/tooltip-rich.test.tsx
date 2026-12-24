// Source rich-content hover assertions and the native focus-only limitation.
import { test, open, expect } from "nsh/test";
test("tooltip shortcut appears beside its label on hover", async () => {
  const app = await open("fixtures/tooltip-rich.tsx", { platform: "macos", reducedMotion: true });
  await app.hover("id:save");
  await app.waitFor("text:Save changes");
  expect(app.texts()).toContain("S");
  const label = app.layout("text:Save changes")!,
    key = app.layout("text:S")!;
  expect(key.x).toBeGreaterThan(label.x + label.width);
  expect(Math.abs(key.y - label.y)).toBeLessThan(5);
  await app.hover("id:outside");
  await app.wait(200);
  expect(app.count("text:Save changes")).toBe(0);
});
for (const colorScheme of ["light", "dark"] as const)
  test(`formatted tooltip preserves title weight and faded inverse detail in ${colorScheme}`, async () => {
    const app = await open("fixtures/tooltip-rich.tsx", { platform: "macos", colorScheme, reducedMotion: true });
    await app.hover("id:status");
    await app.waitFor("text:Started 2 minutes ago");
    expect(app.layout("text:Started 2 minutes ago")!.y).toBeGreaterThan(app.layout("text:Running")!.y);
    expect(app.spanStyle("text:Running").fontWeight).toBe(600);
    expect(app.spanStyle("text:Started 2 minutes ago").color).not.toBe(app.spanStyle("text:Outside the hints").color);
  });
test("keyboard shortcut tooltip retains the native hover-only limitation", async () => {
  const app = await open("fixtures/tooltip-rich.tsx", { platform: "macos", reducedMotion: true });
  await app.keyboard.press("tab");
  await app.wait(200);
  expect(app.count("text:Save changes")).toBe(0);
  await app.hover("id:save");
  await app.waitFor("text:Save changes");
});

for (const colorScheme of ["light", "dark"] as const)
  test(`inverted tooltip search marks inherit the surface ink in ${colorScheme}`, async () => {
    const app = await open("fixtures/tooltip-rich.tsx", { platform: "macos", colorScheme, reducedMotion: true });
    await app.hover("id:quote");
    await app.waitFor("text:From the answer");
    expect(app.spanStyle("text:cache").color).toBe(app.spanStyle("text: key").color);
    expect(app.spanStyle("text:From the answer").color).not.toBe(app.spanStyle("text:Outside the hints").color);
  });
