// Source composition plays exercise separate popup search and inline grouped checkbox selection.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/combobox-composed.tsx";
test("Combobox InPopup: button opens separate muted search and keyboard selection updates the trigger", async () => {
  using app = await open(fixture, { platform: "macos", width: 650, height: 700 });
  await app.press("role:combobox[Tool]");
  await app.type("id:popup-query", "lin");
  expect(app.value("id:popup-query")).toBe("lin");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Linear");
  expect(app.count("role:listbox[Tools]")).toBe(0);
});
test("Combobox CheckboxIndicator: inline keyboard selection and external group menu choose only shown options", async () => {
  using app = await open(fixture, { platform: "macos", width: 650, height: 700 });
  expect(app.accessibility("role:option[acme-small]")!.selected).toBe(true);
  expect(app.accessibility("role:option[acme-large]")!.selected).toBe(false);
  expect(app.count("id:combobox-check:acme-large")).toBe(1);
  const box = app.layout("id:combobox-check:acme-large")!,
    option = app.layout("role:option[acme-large]")!;
  expect(box.x - option.x).toBeLessThan(12);
  await app.type("id:inline-query", "model");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:option[model-5]")!.selected).toBe(true);
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  await app.type("id:inline-query", "5-mini");
  expect(app.count("role:option")).toBe(1);
  await app.press("role:button[Groups]");
  await app.press("role:menuitemcheckbox[Models]");
  expect(app.texts()).toContain("3 chosen");
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:menu") === 0);
  await app.type("id:inline-query", " ");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  expect(app.accessibility("role:option[model-4]")!.selected).toBe(false);
  expect(app.accessibility("role:option[model-5-mini]")!.selected).toBe(true);
});
