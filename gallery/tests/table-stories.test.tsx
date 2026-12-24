// Table source plays exercise native menu focus, in-cell selection and editing.
import { test, open, expect } from "nsh/test";
test("table action menu restores keyboard focus and acts on its own row", async () => {
  const app = await open("fixtures/table-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 8 && app.viewStyle("id:action-acme")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:action-acme")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.keyboard.press("down");
  await app.keyboard.press("escape");
  await app.wait(300);
  expect(app.count("role:menu")).toBe(0);
  expect(app.viewStyle("id:action-acme")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action: Duplicate acme");
});
test("table cell select changes assignee with keyboard arrows", async () => {
  const app = await open("fixtures/table-stories.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  await app.waitFor("role:listbox");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.count("role:listbox")).toBe(0);
  expect(app.texts()).toContain("Assigned: acme");
  expect(app.accessibility("role:combobox[Assignee for Summarise thread]")?.name).toBe("Assignee for Summarise thread");
});
test("table input is reachable by Tab and edits only its own row", async () => {
  const app = await open("fixtures/table-stories.tsx", { platform: "macos" });
  const input = "role:spinbutton[Max calls for Web search]";
  for (let n = 0; n < 4; n++) await app.keyboard.press("tab");
  await app.keyboard.press("mod+a");
  await app.type(input, "8");
  expect(app.value(input)).toBe("8");
  expect(app.value("role:spinbutton[Max calls for Code runner]")).toBe("2");
  await app.keyboard.press("up");
  expect(app.value(input)).toBe("9");
  await app.keyboard.press("mod+a");
  await app.type(input, "-5");
  await app.keyboard.press("enter");
  expect(app.value(input)).toBe("0");
});
test("table badges retain column alignment and stay inside cells", async () => {
  const app = await open("fixtures/table-stories.tsx", { platform: "macos" });
  const done = app.layout("id:badge-acme >> text:Done")!,
    pending = app.layout("text:Pending")!,
    first = app.layout("id:badge-acme")!,
    second = app.layout("id:badge-example")!;
  expect(first.width).toBe(second.width);
  expect(first.x).toBe(second.x);
  expect(done.x).toBe(pending.x);
  expect(done.x + done.width).toBeLessThan(first.x + first.width);
  expect(pending.x + pending.width).toBeLessThan(second.x + second.width);
  expect(app.layout("id:action-cell-acme")?.x).toBe(app.layout("id:action-cell-example")?.x);
});
