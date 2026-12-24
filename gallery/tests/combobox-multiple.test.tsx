// Composed chips retain an empty query so Backspace removes the last selected value.
import { test, open, expect } from "nsh/test";
test("Combobox Multiple: choosing clears the query and empty Backspace removes only the last chip", async () => {
  using app = await open("fixtures/combobox-multiple.tsx", { platform: "macos" });
  await app.type("id:tools", "git");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: shell,git");
  // nsh-base's input gives screen readers the chosen titles as its value; the query it shows is
  // the caller's, cleared by onChange.
  expect(app.texts()).toContain("Query: ");
  expect(app.value("id:tools")).toBe("Shell, GitHub");
  await app.keyboard.press("escape");
  await app.keyboard.press("backspace");
  expect(app.texts()).toContain("Selected: shell");
  // agentui's chips are each named "Remove" (ComboboxChip's remove button), not by their item.
  expect(app.count("role:button[Remove]")).toBe(1);
  expect(app.texts()).not.toContain("GitHub");
});
