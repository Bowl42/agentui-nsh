// Source Default checks full-width spelling, stronger current tint and readable contrast on all surfaces.
import { open, test, expect } from "nsh/test";
const rgba = (hex: string) =>
  [0, 2, 4, 6].map((offset, i) =>
    i === 3
      ? hex.length > 7
        ? parseInt(hex.slice(7, 9), 16) / 255
        : 1
      : parseInt(hex.slice(1 + offset, 3 + offset), 16),
  );
const over = (ink: number[], fill: number[]) => ink.slice(0, 3).map((v, i) => v * ink[3] + fill[i] * (1 - ink[3]));
const luminance = (rgb: number[]) =>
  rgb
    .map((v) => v / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
const distance = (a: number[], b: number[]) => Math.sqrt(a.reduce((sum, v, i) => sum + (v - b[i]) ** 2, 0));
for (const colorScheme of ["light", "dark"] as const)
  test("Default preserves full-width matches and contrast on every surface " + colorScheme, async () => {
    using app = await open("./fixtures/search-surfaces.tsx", {
      platform: "macos",
      colorScheme,
      width: 800,
      height: 600,
    });
    for (const surface of ["background", "muted", "card"]) {
      const root = `id:${surface}`;
      const base = rgba(app.viewStyle(root)!.backgroundColor!);
      const first = app.spanStyle(root + " >> text:Deploy");
      const current = app.spanStyle(root + " >> text:ＤＥＰＬＯＹ");
      expect(first.color).toBe(current.color);
      const fills = [first, current].map((s) => over(rgba(s.backgroundColor!), base));
      expect(distance(fills[0], base.slice(0, 3))).toBeGreaterThan(8);
      expect(distance(fills[1], base.slice(0, 3))).toBeGreaterThan(distance(fills[0], base.slice(0, 3)));
      for (const fill of fills) {
        const foreground = luminance(over(rgba(current.color!), fill)),
          background = luminance(fill);
        expect((Math.max(foreground, background) + 0.05) / (Math.min(foreground, background) + 0.05)).toBeGreaterThan(
          4.5,
        );
      }
    }
    expect(app.texts().filter((t) => t === "Deploy the images, then ＤＥＰＬＯＹ the cache.").length).toBe(3);
  });
