// Source SidebarOptions and AddProject plays use controlled state and an actual folder dialog.
import { test, open, expect } from "nsh/test";
const shell = () => open("fixtures/sidebar-options-stories.tsx", { platform: "macos", width: 1000, height: 800 });
test("SidebarOptions retains caller folds, unlimited rows, hints and metadata", async () => {
  const app = await shell();
  expect(app.accessibility("role:button[api Worker]")?.expanded).toBe(true);
  expect(app.texts()).toContain("$0.31");
  expect(app.texts()).toContain("Conversation 8");
  expect(app.texts().some((t) => t.startsWith("Show all"))).toBe(false);
  expect(app.accessibility("role:button[web]")?.expanded).toBe(false);
  await app.press("role:button[web]");
  expect(app.texts()).toContain("Changed: web: true");
  expect(app.accessibility("role:button[web]")?.expanded).toBe(true);
  expect(app.texts()).toContain("Pricing page");
});
test("AddProject aligns the heading action and inserts the chosen nested folder", async () => {
  const app = await shell();
  const add = app.layout("role:button[Add project]")!,
    label = app.layout("text:Projects")!;
  expect(Math.abs(add.y + add.height / 2 - label.y - label.height / 2)).toBeLessThanOrEqual(0.5);
  await app.press("role:button[Add project]");
  expect(app.count("role:dialog[Choose a folder]")).toBe(1);
  expect(app.texts()).toContain("On This computer");
  await app.press("role:option[code]");
  await app.press("role:option[example]");
  await app.press("role:button[Choose]");
  expect(app.count("role:dialog[Choose a folder]")).toBe(0);
  expect(app.count("role:button[example]")).toBe(1);
});
