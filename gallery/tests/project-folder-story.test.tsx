// Ports the source footer workflow: open folders, navigate, choose, then retain the new project.
import { test, open, expect } from "nsh/test";
test("ProjectPicker Footer chooses a nested folder and appends its project", async () => {
  const app = await open("fixtures/project-folder-story.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.press("id:folder-project");
  await app.press("role:button[Browse folders…]");
  expect(app.count("role:dialog[Choose a folder]")).toBe(1);
  await app.press("role:option[code]");
  await app.press("role:option[example]");
  await app.press("role:button[Choose]");
  expect(app.count("role:dialog[Choose a folder]")).toBe(0);
  // Dismiss the underlying picker if the platform kept its popover open.
  await app.keyboard.press("escape");
  expect(app.accessibility("id:folder-project")?.name).toBe("Project: example");
  expect(app.texts()).toContain("Browsed: 1");
  await app.press("id:folder-project");
  expect(app.texts()).toContain("example");
});
