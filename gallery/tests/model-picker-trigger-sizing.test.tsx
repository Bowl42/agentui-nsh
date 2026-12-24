// Design review: ghost model pills hug text while the field variant fills available width.
import { test, open, expect } from "nsh/test";
test("Model pills hug their labels and field triggers stretch", async () => {
  const app = await open("fixtures/model-picker-trigger-sizing.tsx", { platform: "macos", width: 600, height: 400 });
  const field = app.layout("id:field")!;
  expect(field.width).toBe(368);
  for (const id of ["small", "stale", "empty"]) {
    const pill = app.layout(`id:${id}`)!;
    expect(pill.width).toBeLessThan(180);
    expect(pill.height).toBe(28);
  }
  expect(app.layout("id:stale")!.width).toBeGreaterThan(app.layout("id:small")!.width);
});
