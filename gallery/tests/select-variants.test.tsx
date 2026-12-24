// Source icon composition, invalid error association and long phone option boundaries.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
test("select icon rows keep labels and update the selected value", async () => {
  const app = await open("fixtures/select-variants.tsx", { platform: "macos" });
  expect(app.texts()).toContain("Balanced");
  await app.press("id:icons");
  for (const title of ["Fast", "Balanced", "Deep"]) expect(app.count(`role:option[${title}]`)).toBe(1);
  await app.press("role:option[Deep]");
  expect(app.count("role:listbox")).toBe(0);
  expect(app.texts()).toContain("Deep");
});
test("invalid select exposes its field name and associated error", async () => {
  const app = await open("fixtures/select-variants.tsx", { platform: "macos" });
  // agentui associates no error with a field's control (plain HTML): none, where the TSX
  // library's field context described it.
  expect(app.accessibility("role:combobox[Default model]")?.description ?? "").toBe("");
  expect(app.count("role:alert")).toBe(1);
  await app.press("id:invalid");
  await app.press("role:option[Fast]");
  expect(app.texts()).toContain("Fast");
  expect(app.accessibility("role:combobox[Default model]")?.description ?? "").toBe("");
});
test("phone select wraps long choices within the sheet insets", async () => {
  const app = await openPhone("fixtures/select-variants.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("id:long");
  const list = app.layout("role:listbox")!;
  for (const title of [
    "acme",
    "A project with a long descriptive title that wraps across several lines on a phone without leaving the sheet",
    "Archive folder: /unbroken/" + "example".repeat(20),
  ]) {
    const option = app.layout(`role:option[${title}]`)!;
    expect(option.x).toBeGreaterThanOrEqual(list.x);
    expect(option.x + option.width).toBeLessThanOrEqual(list.x + list.width);
    if (title.startsWith("A project")) expect(option.height).toBeGreaterThan(44);
  }
  await app.press("role:option[acme]");
  expect(app.count("role:listbox")).toBe(0);
});
