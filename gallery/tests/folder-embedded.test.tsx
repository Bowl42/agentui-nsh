// Source Embedded, EmbeddedAutoFocus and FilesDimmed interactions on the native tree.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/folder-embedded.tsx";
const options = { width: 900, height: 700, platform: "macos" as const };
test("FolderPicker Embedded: caller validation announces status and disables choosing", async () => {
  using app = await open(fixture, options);
  expect(app.count("role:dialog")).toBe(0);
  await app.press("role:option[Documents]");
  expect(app.accessibility("id:folder-status")?.name).toBe("Not a git repository");
  expect(app.enabled("role:button[Choose]")).toBe(false);
});
test("FolderPicker EmbeddedAutoFocus: newly shown panel accepts keyboard input immediately", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Autofocus panel]");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("x");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selection x");
});
test("FolderPicker FilesDimmed: disabled file cannot select and arrow focus stops on last folder", async () => {
  using app = await open(fixture, options);
  expect(app.enabled("role:option[readme.txt]")).toBe(false);
  await expect(app.press("role:option[readme.txt]")).rejects.toThrow();
  expect(app.texts()).toContain("Selection ");
  await app.press("role:option[Pictures]");
  await app.keyboard.press("down");
  expect(app.accessibility("role:option[Pictures]")?.selected).toBe(true);
  expect(app.accessibility("role:option[readme.txt]")?.selected).toBe(false);
  expect(app.texts()).toContain("Selection pictures");
});
