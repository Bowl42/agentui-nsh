// Ports typed-path selection and Escape draft restoration from the source story.
import { test, open, expect } from "nsh/test";
test("FolderPicker TypedPath: submit selects a loaded folder and Escape restores its path", async () => {
  using app = await open("./fixtures/folder-picker-stories.tsx", { width: 900, height: 700 });
  await app.press("role:button[Choose folder]");
  await app.type("id:folder-path", "");
  await app.keyboard.press("mod+a");
  await app.type("id:folder-path", "acme/docs");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:option[docs]")?.selected).toBe(true);
  await app.type("id:folder-path", "/edited");
  expect(app.enabled("role:button[Choose]")).toBe(false);
  await app.keyboard.press("escape");
  expect(app.count("role:dialog[Choose a folder]")).toBe(1);
  expect(app.enabled("role:button[Choose]")).toBe(true);
  await app.press("role:button[Choose]");
  expect(app.texts()).toContain("Chosen docs");
  expect(app.texts()).toContain("Navigated acme/docs");
});
