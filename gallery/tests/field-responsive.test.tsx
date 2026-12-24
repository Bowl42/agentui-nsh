// Matches source Responsive and ResponsiveNarrow with measured container geometry and retained input state.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("responsive fields follow their group width and retain edited values", async () => {
  using app = await open("./fixtures/field-responsive.tsx", { platform: "macos", width: 900, height: 700 });
  const group = () => app.layout("id:fields")!;
  await app.type("id:name", "acme");
  expect(app.layout("id:name")!.width).toBe(320);
  expect(app.layout("id:name")!.y).toBeGreaterThan(
    app.layout("text:Display name")!.y + app.layout("text:Display name")!.height,
  );
  for (const width of [448, 768]) {
    await app.press(String(width));
    const gap = width === 768 ? 24 : 16;
    const column = (width - 11 * gap) / 12;
    await app.waitUntil(() => Math.abs(app.layout("id:name")!.x - group().x - 4 * (column + gap)) < 1);
    expect(Math.abs(app.layout("id:name")!.width - (8 * column + 7 * gap))).toBeLessThan(1);
    expect(app.layout("text:Enter a whole address.")!.x).toBe(app.layout("id:email")!.x);
    for (const id of ["notify", "theme"]) {
      const box = app.layout(`id:${id}`)!;
      expect(Math.abs(box.x + box.width - group().x - width)).toBeLessThan(1);
      expect(box.width).toBeLessThan(8 * column + 7 * gap);
    }
  }
  expect(app.layout("id:notify")!.y).toBe(app.layout("text:Notifications")!.y);
  expect(app.value("id:name")).toBe("acme");
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/field-responsive-${scheme}.png`);
    }
  await app.press("320");
  await app.waitUntil(() => app.layout("id:name")!.width === 320);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/field-responsive-narrow-${scheme}.png`);
    }
  expect(app.value("id:name")).toBe("acme");
});

test("responsive fields stack at phone width without losing label activation", async () => {
  if (!(await isHeadless())) return;
  using app = await open("./fixtures/field-responsive.tsx", { platform: "ios", width: 390, height: 844 });
  const label = app.layout("text:Display name")!;
  const input = app.layout("id:name")!;
  expect(input.width).toBe(app.layout("id:fields")!.width);
  expect(input.y).toBeGreaterThan(label.y + label.height);
  await app.press("text:Display name");
  await app.keyboard.press("s");
  expect(app.value("id:name")).toBe("s");
});
