// Source icon compositions and state ink; image tint is not exposed by nsh/test.
import { test, open, expect } from "nsh/test";
test("alert icon slot reserves room for title description and wrapped text", async () => {
  const app = await open("fixtures/alert-variants.tsx", { platform: "macos" });
  for (const [id, word] of [
    ["icon-title", "Run finished"],
    ["icon-description", "Description without a title."],
    ["icon-long", "A long alert title wraps across multiple lines while keeping room for its leading icon."],
  ] as const) {
    const alert = app.layout(`id:${id}`)!,
      text = app.layout(`text:${word}`)!;
    expect(text.x - alert.x).toBe(37);
    expect(text.x + text.width).toBeLessThanOrEqual(alert.x + alert.width - 12);
    expect(text.y).toBeGreaterThanOrEqual(alert.y + 8);
  }
  expect(
    app.layout("text:A long alert title wraps across multiple lines while keeping room for its leading icon.")!.height,
  ).toBeGreaterThan(app.layout("text:Run finished")!.height);
});
for (const colorScheme of ["light", "dark"] as const)
  test(`alert status variants keep neutral titles and muted descriptions in ${colorScheme}`, async () => {
    const app = await open("fixtures/alert-variants.tsx", { platform: "macos", colorScheme });
    for (const variant of ["success", "warning", "info"]) {
      expect(app.accessibility(`id:status-${variant}`)?.role).toBe("alert");
      expect(app.spanStyle(`text:${variant} title`).color).toBe(app.spanStyle("text:Normal ink").color);
      expect(app.spanStyle(`text:${variant} description`).color).toBe(app.spanStyle("text:Muted ink").color);
    }
    expect(app.spanStyle("text:Unsaved changes").color).not.toBe(app.spanStyle("text:Warning ink").color);
    await app.press("role:button[Save]");
    expect(app.texts()).toContain("Saved: 1");
  });
