// Source compact pill geometry and idle/send/stop transitions on touch screens.
import { test, expect, open } from "nsh/test";
import { openPhone } from "./phone";
for (const width of [320, 375, 390, 430]) {
  test(`Phone${width} keeps add editor and microphone in a 48 point pill`, async () => {
    const app = await openPhone("./fixtures/composer-line.tsx", { width, height: 700 });
    if (!app) return;
    const frame = app.layout("id:composer")!;
    const add = app.layout("label:Add and settings")!;
    const mic = app.layout("label:Voice input")!;
    const editor = app.layout("id:composer:editor")!;
    expect(frame.height).toBe(48);
    expect(app.shows("label:Send")).toBe(false);
    expect(Math.round(add.y + add.height / 2)).toBe(Math.round(frame.y + frame.height / 2));
    expect(Math.round(mic.y + mic.height / 2)).toBe(Math.round(frame.y + frame.height / 2));
    expect(add.x + add.width <= editor.x).toBe(true);
    expect(editor.x + editor.width <= mic.x).toBe(true);
    expect(frame.x + frame.width <= width).toBe(true);
  });
}
test("Sends replaces the idle microphone and restores it after sending", async () => {
  const app = await openPhone("./fixtures/composer-line.tsx", { width: 390, height: 700 });
  if (!app) return;
  await app.type("id:composer:editor", "Tag it");
  expect(app.shows("label:Voice input")).toBe(false);
  await app.press("label:Send");
  expect(app.shows("Sent: Tag it")).toBe(true);
  expect(app.shows("label:Voice input")).toBe(true);
});
test("Running replaces microphone with Stop until stopped", async () => {
  const app = await openPhone("./fixtures/composer-line.tsx", { width: 390, height: 700 });
  if (!app) return;
  await app.press("Run");
  expect(app.shows("label:Voice input")).toBe(false);
  await app.press("label:Stop");
  expect(app.shows("label:Voice input")).toBe(true);
});
test("On forces a 44 point pill in a wide desktop window", async () => {
  const app = await open("./fixtures/composer-line.tsx", { platform: "macos", width: 1024, height: 700 });
  await app.press("On");
  expect(app.layout("id:composer")!.height).toBe(44);
  expect(app.shows("label:Add and settings")).toBe(true);
});
for (const sends of [false, true]) {
  test(sends ? "TouchEnterSends submits when explicitly enabled" : "TouchEnter adds a newline by default", async () => {
    const app = await openPhone("./fixtures/composer-line.tsx", { width: 390, height: 700 });
    if (!app) return;
    if (sends) await app.press("Enter sends");
    await app.type("id:composer:editor", "Hello");
    await app.keyboard.press("enter");
    expect(app.value("id:composer:editor")).toBe(sends ? "" : "Hello\n");
    expect(app.shows("Sent: Hello")).toBe(sends);
  });
}
test("Off keeps Send in the full toolbar on a phone", async () => {
  const app = await openPhone("./fixtures/composer-line.tsx", { width: 390, height: 700 });
  if (!app) return;
  await app.press("Off");
  expect(app.shows("label:Add and settings")).toBe(false);
  expect(app.shows("id:composer:toolbar")).toBe(true);
  expect(app.shows("label:Send")).toBe(true);
});
test("Editing shows Save and hides idle voice", async () => {
  const app = await openPhone("./fixtures/composer-line.tsx", { width: 390, height: 700 });
  if (!app) return;
  await app.press("Edit");
  expect(app.shows("Editing your message")).toBe(true);
  expect(app.shows("label:Save")).toBe(true);
  expect(app.shows("label:Voice input")).toBe(false);
});
test("EditingCancel gives Escape to the edit callback", async () => {
  const app = await open("./fixtures/composer-line.tsx", { platform: "macos", width: 640, height: 700 });
  await app.press("Edit");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("escape");
  expect(app.shows("Cancelled")).toBe(true);
  expect(app.shows("label:Save")).toBe(false);
});
test("Attachments stay above the compact editor and enable Send", async () => {
  const app = await openPhone("./fixtures/composer-line.tsx", { width: 390, height: 700 });
  if (!app) return;
  await app.press("Attach sample");
  const file = app.layout("text:notes.txt")!;
  const editor = app.layout("id:composer:editor")!;
  expect(file.y + file.height <= editor.y).toBe(true);
  await app.press("label:Send");
  expect(app.shows("Sent: notes.txt")).toBe(true);
});
test("Shelf leaves the empty phone frame at 48 points", async () => {
  const app = await openPhone("./fixtures/composer-line.tsx", { width: 390, height: 700 });
  if (!app) return;
  await app.press("Shelf");
  expect(app.shows("Working in a sandbox")).toBe(true);
  expect(app.layout("id:composer:frame")!.height).toBe(48);
});
