// Native captures verify the real status shapes and reduced-motion spinner, not style names.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const scheme of ["light", "dark"] as const)
  test(`status palette capture and reduced motion ${scheme}`, async () => {
    if (await isHeadless()) return;
    using app = await open("fixtures/status-tones.tsx", {
      platform: "macos",
      width: 600,
      height: 400,
      reducedMotion: true,
    });
    await app.setColorScheme(scheme);
    const first = await app.screenshot(`out/status-${scheme}-a.png`);
    await app.wait(700);
    const second = await app.screenshot(`out/status-${scheme}-b.png`);
    expect(first.length === second.length && first.every((b, i) => b === second[i])).toBe(true);
  });

test("Tooltip pointer leaves cleanly but containing-row focus cannot open a descendant hint", async () => {
  using app = await open("fixtures/status-tones.tsx", { platform: "macos", width: 600, height: 400 });
  await app.hover("id:hover-status");
  await app.waitFor("text:Needs you");
  await app.hover("text:Next row");
  await app.waitUntil(() => app.count("text:Needs you") === 0);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:status-row")?.opacity).toBe(0.75);
  expect(app.accessibility("id:status-row")?.name).toBe("Fix the slow deploy Failed");
  expect(app.count("text:Failed")).toBe(0);
});
