// Checks observable palette and busy replacement; ring stroke and rotation need native image review.
import { open, test, expect } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const) {
  test(`Tones and Grey keep distinct fills and neutral grey dots in ${colorScheme}`, async () => {
    using app = await open("./fixtures/status-tones.tsx", { platform: "macos", width: 600, height: 400, colorScheme });
    const colored = ["neutral", "info", "success", "destructive"].map(
      (tone) => app.viewStyle(`id:tone:${tone}:shape`)!.backgroundColor,
    );
    expect(new Set(colored).size).toBe(4);
    const grey = ["neutral", "info", "success"].map((tone) => app.viewStyle(`id:grey:${tone}:shape`)!.backgroundColor);
    expect(new Set(grey).size).toBe(1);
    const color = grey[0]!;
    expect(color.slice(1, 3)).toBe(color.slice(3, 5));
    expect(color.slice(3, 5)).toBe(color.slice(5, 7));
    expect(app.viewStyle("id:grey:destructive:shape")!.backgroundColor).not.toBe(color);
    expect(app.layout("id:tone:warning:shape")!.width).toBe(10);
    expect(app.layout("id:tone:neutral:shape")!.width).toBe(8);
  });
}
test("Busy replaces the dot with a named busy spinner", async () => {
  using app = await open("./fixtures/status-tones.tsx", { platform: "macos", width: 600, height: 400 });
  expect(app.accessibility("id:busy")!.busy).toBe(true);
  expect(app.accessibility("id:busy")!.name).toBe("Running");
  expect(app.count("id:busy:shape")).toBe(0);
  expect(app.count("id:busy:spinner")).toBe(1);
});
