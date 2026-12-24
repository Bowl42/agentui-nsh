// Verifies native conversation restoration and preserved position when loading earlier history.
import { expect, open, test } from "nsh/test";
test("restores the visible message and offset after remount", async () => {
  const app = await open("./scroller/RestoreApp.tsx", { width: 800, height: 700 });
  await app.press("Go to message");
  await app.wait(100);
  const view = app.layout("id:viewport")!;
  const before = app.layout("id:sample-20")!;
  expect(Math.abs(before.y - view.y + 17)).toBeLessThan(1.5);
  await app.press("Save and leave");
  await app.press("Return");
  await app.wait(200);
  const after = app.layout("id:sample-20")!;
  expect(Math.abs(after.y - app.layout("id:viewport")!.y - (before.y - view.y))).toBeLessThan(1.5);
});

test("history loaded by the start callback keeps the former first row in place", async () => {
  const app = await open("./scroller/RestoreApp.tsx", { width: 800, height: 700 });
  await app.press("To start");
  await app.wait(200);
  expect(app.texts().includes("History loaded")).toBe(true);
  const row = app.layout("id:sample-0")!;
  expect(Math.abs(row.y - app.layout("id:viewport")!.y)).toBeLessThan(1.5);
});
