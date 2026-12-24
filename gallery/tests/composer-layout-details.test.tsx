// Source joined shelf geometry, wide tools, compact suggestions and attachment shortcut.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-layout-details.tsx", { platform: "macos", width: 768, height: 640 });
test("StackedShelves joins both shelves without a gap and insets them from the frame", async () => {
  const app = await start();
  const upper = app.layout("id:upper")!,
    lower = app.layout("id:lower")!,
    frame = app.layout("id:composer:frame")!;
  expect(Math.abs(upper.y + upper.height - lower.y) < 1).toBe(true);
  for (const shelf of [upper, lower]) {
    expect(shelf.width < frame.width).toBe(true);
    expect(shelf.x > frame.x).toBe(true);
    expect(shelf.x + shelf.width < frame.x + frame.width).toBe(true);
  }
});
test("PickFilesShortcut invokes the Attach callback and honors the file limit", async () => {
  const app = await start();
  await app.type("id:composer:editor", "");
  await app.keyboard.press("ctrl+u");
  await app.waitFor("notes.pdf");
  expect(app.shows("Picker calls: 1")).toBe(true);
  await app.keyboard.press("ctrl+u");
  expect(app.shows("Picker calls: 1")).toBe(true);
});
test("Wide exposes Permissions and Send directly at 768 points", async () => {
  const app = await open("./fixtures/composer-wide.tsx", { platform: "macos", width: 768, height: 640 });
  expect(app.shows("Add and settings")).toBe(false);
  expect(app.shows("label:Permissions: Ask first")).toBe(true);
  expect(app.shows("label:Send")).toBe(true);
});
test("Suggestions accepts a mention from the compact editor", async () => {
  const app = await open("./fixtures/composer-rich-bottom.tsx", { platform: "macos", width: 390, height: 640 });
  await app.type("id:composer:editor", "@app");
  await app.waitFor("role:listbox");
  const list = app.layout("role:listbox")!,
    frame = app.layout("id:composer:frame")!;
  expect(list.y + list.height <= frame.y).toBe(true);
  await app.keyboard.press("enter");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: @app.ts ");
});
