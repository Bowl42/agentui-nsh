// Isolates grouped filtering from the native API's missing section accessibility and footer slot.
import { test, open, expect } from "nsh/test";
test("native grouped combobox filters Europe rows without exposing a named section group", async () => {
  const app = await open("fixtures/combobox-groups.tsx", { platform: "macos" });
  await app.type("id:region", "eu-");
  expect(app.count("role:option")).toBe(2);
  expect(app.texts()).toContain("Europe");
  expect(app.texts()).not.toContain("Americas");
  expect(app.count("role:group[Europe]")).toBe(0);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.value("id:region")!.startsWith("eu-")).toBe(true);
});
