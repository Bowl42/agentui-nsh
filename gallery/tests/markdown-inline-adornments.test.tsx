// Source chip punctuation stays one inline box; decorative link icons retain native links.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("ChipPunctuation keeps the trailing period inside the chip baseline box", async () => {
  using app = await open("./fixtures/markdown-inline-adornments.tsx", { platform: "macos", width: 700, height: 600 });
  expect(app.count("id:chips:chip-link")).toBe(1);
  const pair = app.layout("id:chips:chip-link")!,
    chip = app.layout("text:spec.pdf")!,
    period = app.layout("id:chips:chip-link >> text:.")!;
  expect(period.y).toBeGreaterThanOrEqual(pair.y);
  expect(period.y).toBeLessThan(pair.y + pair.height);
  expect(period.x).toBeGreaterThan(chip.x);
  expect(app.texts().some((text) => text.includes("plain link"))).toBe(true);
  expect(app.texts().some((text) => text.includes("inline code"))).toBe(true);
});
test("LinkIcons renders three fourteen-point inline decorations beside native links", async () => {
  using app = await open("./fixtures/markdown-inline-adornments.tsx", { platform: "macos", width: 700, height: 600 });
  expect(app.count("id:icons:link-icon")).toBe(3);
  for (let i = 0; i < 3; i++) {
    const icon = app.layout(`id:icons:link-icon >> nth=${i}`)!;
    expect(icon.width).toBe(14);
    expect(icon.height).toBe(14);
  }
  const last = app.layout("id:icons:link-icon >> nth=2")!;
  const lineText = app.texts().find((text) => text.startsWith("See "))!;
  const line = app.layout("text:" + lineText)!;
  expect(Math.abs(last.y + last.height / 2 - line.y - line.height / 2)).toBeLessThanOrEqual(1);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/markdown-inline-${scheme}.png`);
    }
});
