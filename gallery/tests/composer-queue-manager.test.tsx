// Manager selection remains visible while editing; phone shelves open a full-screen queue.
import { open, test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("ManagerSelected shows the selection hint and edits a row by keyboard", async () => {
  const app = await open("./fixtures/composer-queue-manager.tsx", { width: 900, height: 800, platform: "macos" });
  await app.press("Manage queue");
  for (const n of [2, 3, 5]) await app.press(`label:Select message ${n}`);
  await app.waitFor("role:toolbar[3 selected]");
  expect(app.shows("Esc to clear")).toBe(true);
  expect(app.layout("id:queue:manager:2")!.y - app.layout("id:queue:manager:1")!.y).toBe(40);
  const before = app.layout("id:queue:text-box:manager:4")!,
    row = app.layout("id:queue:manager:4")!;
  await app.press("label:Select message 4");
  await app.keyboard.press("e");
  await app.waitFor("id:queue:edit");
  const input = app.layout("id:queue:edit")!,
    after = app.layout("id:queue:manager:4")!;
  expect(input.x - after.x).toBe(before.x - row.x);
  expect(input.y - after.y).toBe(before.y - row.y);
  expect(app.layout("role:button[Save]")!.y - input.y - input.height).toBe(8);
  await app.keyboard.press("escape");
  await app.keyboard.press("escape");
  expect(app.shows("role:toolbar[4 selected]")).toBe(false);
});
test("Phone shows one queue summary and opens a full window manager", async () => {
  const app = await openPhone("./fixtures/composer-queue-manager.tsx", { width: 390, height: 844 });
  if (!app) return;
  expect(app.shows("id:queue:1")).toBe(false);
  await app.press("Queued draft 1 +11");
  await app.waitFor("role:dialog[Queue]");
  const box = app.layout("role:dialog[Queue]")!;
  expect(box.width).toBe(390);
  expect(box.height).toBe(844);
});
