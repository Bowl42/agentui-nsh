// Source Actions and Attachments: thumbnails, focus-revealed commands and focus after removal.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-queue-details.tsx", { platform: "macos", width: 800, height: 500 });
test("Attachments shows two thumbnail tiles beside the file count", async () => {
  const app = await start();
  expect(app.shows("role:region[Waiting: 3]")).toBe(true);
  expect(app.shows("2 files")).toBe(true);
  for (const id of ["image", "file"]) {
    expect(app.layout("id:queue:thumb:" + id)!.width).toBe(20);
    expect(app.layout("id:queue:thumb:" + id)!.height).toBe(20);
  }
});
test("Position formatters can read the first and last queue items by one-based position", async () => {
  const app = await start();
  expect(app.shows("label:Move Use this mock")).toBe(true);
  expect(app.shows("label:Move Run the checks")).toBe(true);
});
test("Fixed queue actions return focus to the next or previous action after sending and removing", async () => {
  const app = await start();
  expect(app.viewStyle("id:queue:actions:second")?.opacity).toBe(0);
  await app.hover("id:queue:second");
  expect(app.viewStyle("id:queue:actions:second")?.opacity).toBe(1);
  expect(app.accessibility("id:queue:second >> label:Send now")?.description).toBe("Then open a review");
  await app.press("id:queue:second >> label:Send now");
  await app.waitFor("Sent: second");
  await app.waitFor("role:region[Waiting: 2]");
  await app.waitUntil(() => app.viewStyle("id:queue:actions:third")?.opacity === 1);
  await app.keyboard.press("space");
  await app.waitFor("Edited: third");
  await app.press("id:queue:third >> label:Remove");
  await app.waitUntil(() => !app.shows("id:queue:third"));
  expect(app.shows("Removed from the queue")).toBe(true);
  await app.waitUntil(() => app.viewStyle("id:queue:actions:first")?.opacity === 1);
  await app.keyboard.press("space");
  await app.waitFor("Edited: first");
});
