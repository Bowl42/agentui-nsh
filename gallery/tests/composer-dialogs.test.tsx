// Native behavior checks for cover pages and small field forms.
import { test, open, expect } from "nsh/test";
test("field dialog validates, saves with Return, and cancels without committing", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:field-dialog");
  await app.press("id:rename");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  await expect(app.press("text:Save")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  await app.keyboard.press("enter");
  await app.type("id:name", "Launch plan");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Launch plan");
  await app.press("id:rename");
  await app.type("id:name", "Discard me");
  await app.press("text:Cancel");
  expect(app.texts()).not.toContain("Discard me");
});
test("cover page filters its body and closes with Back", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:cover-page");
  await app.press("id:cover-open");
  await app.type("id:people-search", "40");
  expect(app.texts()).toContain("Teammate 40");
  expect(app.texts()).not.toContain("Teammate 1");
  await app.press("label:Back");
  expect(app.texts()).not.toContain("Teammate 40");
});
