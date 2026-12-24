// Source shell workflows use the real composer/picker and app-owned page and pagination state.
import { test, open, expect } from "nsh/test";
const shell = () => open("fixtures/shell-workflow-stories.tsx", { platform: "macos", width: 1200, height: 900 });
// On the Rust shell: options named by their name then path or reason without
// the TSX library's " · "; the sidebar's rows are flat (no section wraps the conversations in no
// project, so they are found by name in the sidebar's landmark); an unavailable project keeps
// its menu (agentui gives every project the app's `projectMenu`).
const sidebar = "role:navigation[Projects and conversations]";
test("Default submits through Composer into the selected shell conversation", async () => {
  const app = await shell();
  expect(app.count("role:link[Review app]")).toBe(1);
  await app.type("id:composer:editor", "Check the example");
  await app.keyboard.press("enter");
  expect(app.count("role:header[Check the example]")).toBe(1);
  expect(app.count("role:link[Check the example]")).toBe(1);
  expect(app.value("id:composer:editor")).toBe("");
});
test("NewConversation chooses an available project and opens its newly submitted row", async () => {
  const app = await shell();
  await app.press("role:button[api cli]");
  await app.press("role:button[New conversation]");
  expect(app.count("role:header[New conversation]")).toBe(1);
  await app.press("label:Project: app");
  expect(app.enabled("role:option[archive Offline]")).toBe(false);
  await app.type("label:Search projects", "cli");
  await app.press("role:option[api cli ~/code/api]");
  expect(app.count("label:Project: api")).toBe(1);
  await app.type("id:composer:editor", "Add a health check");
  await app.keyboard.press("enter");
  expect(app.count("role:header[Add a health check]")).toBe(1);
  expect(app.count("label:Project: api")).toBe(0);
  expect(app.count("role:link[Add a health check]")).toBe(1);
  expect(app.count("role:link[Review app]")).toBe(1);
  expect(app.accessibility("role:button[api cli]")?.expanded).toBe(true);
});
test("ShowAll pages five to ten to twelve rows and starts in the same project", async () => {
  const app = await shell();
  const column = app.layout("id:workflow-column")!;
  const inactive = app.viewStyle("role:link[Show all (12)]")?.backgroundColor;
  await app.press("role:link[Show all (12)]");
  expect(app.layout("role:header[app]")!.x).toBe(column.x + 16);
  expect(app.viewStyle("role:link[Show all (12)]")?.backgroundColor).not.toBe(inactive);
  expect(app.texts()).toContain("~/code/app");
  expect(app.count("role:group[Main] >> role:group[Conversations] >> role:link")).toBe(5);
  await app.press("role:button[Load more]");
  expect(app.accessibility("role:button[Load more]")?.busy).toBe(true);
  expect(app.enabled("role:button[Load more]")).toBe(false);
  await app.wait(1700);
  expect(app.count("role:group[Main] >> role:group[Conversations] >> role:link")).toBe(10);
  await app.press("role:button[Load more]");
  await app.wait(1700);
  expect(app.count("role:group[Main] >> role:group[Conversations] >> role:link")).toBe(12);
  expect(app.count("role:button[Load more]")).toBe(0);
  expect(app.count("role:group[Instructions]")).toBe(1);
  await app.press("role:group[Main] >> role:group[Conversations] >> role:link[Review app]");
  expect(app.count("role:header[Review app]")).toBe(1);
  await app.press("role:link[Show all (12)]");
  await app.press("role:group[Main] >> role:button[New conversation]");
  expect(app.count("label:Project: app")).toBe(1);
});
test("NoProject lists unassigned previews and starts a projectless conversation", async () => {
  const app = await shell();
  for (const name of ["Review loose", "loose conversation 2", "loose conversation 5", "Show all (7)"])
    expect(app.count(`${sidebar} >> role:link[${name}]`)).toBe(1);
  await app.press("role:link[Show all (7)]");
  expect(app.count("role:group[Main] >> role:header[Conversations]")).toBe(1);
  expect(app.count("role:group[Main] >> role:link")).toBe(5);
  await app.press("role:button[Load more]");
  await app.wait(1700);
  expect(app.count("role:group[Main] >> role:link")).toBe(7);
  await app.press("role:group[Main] >> role:button[New conversation]");
  expect(app.count("label:Project: No project")).toBe(1);
  await app.type("id:composer:editor", "A loose example");
  await app.keyboard.press("enter");
  expect(app.count(`${sidebar} >> role:link[A loose example]`)).toBe(1);
});
test("Menus keeps More expanded beside its row and applies deletion and project navigation", async () => {
  const app = await shell();
  expect(app.count("role:button[More for archive]")).toBe(1);
  await app.hover("role:link[Review app]");
  await app.press("role:button[More for Review app]");
  const more = app.layout("role:button[More for Review app]")!;
  expect(app.accessibility("role:button[More for Review app]")?.expanded).toBe(true);
  expect(app.layout("role:menu")!.x).toBeGreaterThanOrEqual(more.x + more.width);
  await app.press("role:menuitem[Delete]");
  expect(app.count("role:link[Review app]")).toBe(0);
  await app.hover("role:button[api cli]");
  await app.press("role:button[More for api cli]");
  await app.press("role:menuitem[Open project]");
  expect(app.count("role:header[api]")).toBe(1);
});
test("MenusOnRightClick dismisses native context menus without navigation", async () => {
  const app = await shell();
  await app.rightClick("role:link[Review app]");
  expect(app.count("role:menuitem[Delete]")).toBe(1);

  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:menuitem[Delete]")).toBe(0);

  await app.rightClick("role:button[api cli]");
  expect(app.count("role:menuitem[Open project]")).toBe(1);

  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:menuitem[Open project]")).toBe(0);
});
