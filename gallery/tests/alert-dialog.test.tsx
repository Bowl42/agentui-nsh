// AlertDialog Default and InDialog: initial cancel focus, Escape and focus return.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
test("alert Escape cancels and returns focus to its keyboard trigger", async () => {
  const app = await open("./fixtures/alert-dialog-stories.tsx", { platform: "macos", width: 800, height: 640 });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.wait(200);
  expect(app.accessibility("role:alertdialog[Clear history?]")?.description).toBe(
    "Every conversation in this workspace will be deleted.",
  );
  expect(app.viewStyle("id:cancel")?.opacity).toBe(0.75);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:alertdialog[Clear history?]")).toBe(0);
  expect(app.viewStyle("id:trigger")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.wait(200);
  expect(app.count("role:alertdialog[Clear history?]")).toBe(1);
  await app.press("id:alert:backdrop", { position: { x: 8, y: 8 } });
  expect(app.count("role:alertdialog[Clear history?]")).toBe(1);
  await app.press("id:cancel");
});
test("nested alert Escape preserves its parent dialog", async () => {
  const app = await open("./fixtures/alert-dialog-stories.tsx", { platform: "macos", width: 800, height: 640 });
  await app.press("id:outer-trigger");
  await app.wait(200);
  await app.press("id:inner-trigger");
  await app.wait(200);
  expect(app.count("role:alertdialog[Reset workspace?]")).toBe(1);
  expect(app.viewStyle("id:nested-cancel")?.opacity).toBe(0.75);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:alertdialog[Reset workspace?]")).toBe(0);
  expect(app.count("role:dialog[Workspace settings]")).toBe(1);
});
test("phone alert spans the bottom with primary action above cancel", async () => {
  const app = await openPhone("./fixtures/alert-dialog-stories.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("id:trigger");
  await app.wait(200);
  const box = app.layout("id:alert")!;
  expect(box.x).toBe(0);
  expect(box.width).toBe(390);
  expect(Math.round(box.y + box.height)).toBe(844);
  const primary = app.layout("id:continue")!,
    cancel = app.layout("id:cancel")!;
  expect(primary.y < cancel.y).toBe(true);
  expect(primary.width).toBe(cancel.width);
  await app.press("id:cancel");
  await app.wait(200);
  expect(app.count("role:alertdialog[Clear history?]")).toBe(0);
});
