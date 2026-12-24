// Source plays use actual Tab/Enter/Space rather than pointer focus assumptions.
import { test, open, expect } from "nsh/test";
test("Rows tabs through command code and link and restores search focus", async () => {
  using app = await open("fixtures/trace-keyboard.tsx", { platform: "macos", width: 700, height: 650 });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:command")?.expanded).toBe(true);
  expect(app.shows("text:v24.18.0")).toBe(true);
  expect(app.spanStyle("text:0.2s").fontSize).toBe(12);
  const row = app.layout("id:command")!,
    result = app.layout("id:result")!;
  expect(row.x + row.width - result.x - result.width).toBeLessThan(24);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.shows("role:dialog[Searched example docs]")).toBe(true);
  await app.keyboard.press("escape");
  expect(app.shows("role:dialog[Searched example docs]")).toBe(false);
  await app.keyboard.press("enter");
  expect(app.shows("role:dialog[Searched example docs]")).toBe(true);
});
test("ToolCalls and Reasoning activate with Space and Enter at fourteen points", async () => {
  using app = await open("fixtures/trace-keyboard.tsx", { platform: "macos", reducedMotion: true });
  for (let i = 0; i < 4; i++) await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility("id:failed")?.expanded).toBe(true);
  expect(app.shows("text:command not found: acme")).toBe(true);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.shows("id:reasoning-body")).toBe(true);
  expect(app.spanStyle("text:Thought for 12 seconds").fontSize).toBe(14);
  expect(app.spanStyle("text:Check the build log first.").fontSize).toBe(14);
  await app.keyboard.press("enter");
  expect(app.accessibility("id:reasoning")?.expanded).toBe(false);
});

for (const scheme of ["light", "dark"] as const)
  test(`Shimmer base midpoint and highlight preserve contrast in ${scheme}`, async () => {
    using app = await open("fixtures/trace-keyboard.tsx", { platform: "macos", colorScheme: scheme });
    await app.setColorScheme(scheme);
    const rgb = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
    const luminance = (c: number[]) =>
      c
        .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
        .reduce((v, c, i) => v + c * [0.2126, 0.7152, 0.0722][i]!, 0);
    const bg = rgb(app.viewStyle("id:background")!.backgroundColor!);
    const base = rgb(app.spanStyle("text:Running acme test").color!);
    const highlight = rgb(app.spanStyle("text:Foreground probe").color!);
    const contrast = (c: number[]) => {
      const a = luminance(c),
        b = luminance(bg);
      return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    };
    expect(contrast(base)).toBeGreaterThanOrEqual(4.5);
    // The WGSL mixes sRGB ink and foreground while retaining glyph alpha.
    expect(contrast(highlight)).toBeGreaterThanOrEqual(contrast(base));
    expect(contrast(base.map((v, i) => (v + highlight[i]!) / 2))).toBeGreaterThanOrEqual(contrast(base));
  });
