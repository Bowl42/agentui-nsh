// Field Default and Dark compare native geometry and exercise the separate Auto row.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/model-picker-field-layout.tsx", { platform: "macos", width: 640, height: 640 });
test("Default matches Select geometry and keeps Auto over the model rail", async () => {
  const app = await start();
  await app.setColorScheme("light");
  const field = app.layout("id:field")!,
    select = app.layout("id:language")!;
  expect(field.height).toBe(select.height);
  // agentui's select trigger is as wide as its content (`w-fit`); ModelPicker's field is still the
  // TSX library's, as wide as its column: the widths differ until ModelPicker is ported.
  expect(select.width).toBeLessThan(field.width);
  expect(app.spanStyle("text:Auto")?.fontSize).toBe(app.spanStyle("text:English")?.fontSize);
  await app.press("id:field");
  await app.waitFor("id:model-picker:auto");
  expect(app.accessibility("id:model-picker:auto")?.pressed).toBe("true");
  const auto = app.layout("id:model-picker:auto")!,
    rail = app.layout("role:tablist[Model groups]")!;
  expect(auto.y + auto.height <= rail.y).toBe(true);
  expect(app.count("role:tab[Auto]")).toBe(0);
  await app.press("role:option[Small]");
  await app.waitFor("Value: small");
  await app.press("id:field");
  expect(app.accessibility("id:model-picker:auto")?.pressed).toBe("false");
  await app.press("id:model-picker:auto");
  await app.waitFor("Value: auto");
  expect(app.shows("Unset: 1")).toBe(true);
});
test("Dark retains transparent field backgrounds and matching text metrics", async () => {
  const app = await start();
  await app.setColorScheme("dark");
  expect(app.viewStyle("id:field")?.backgroundColor).toBe(app.viewStyle("id:language")?.backgroundColor);
  expect(app.spanStyle("text:Auto")?.fontSize).toBe(app.spanStyle("text:English")?.fontSize);
  expect(app.spanStyle("text:Auto")?.color).toBe(app.spanStyle("text:English")?.color);
});
