// Source file eligibility with caller-owned selection and the port's attachment row representation.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-files.tsx", { platform: "macos", width: 640, height: 480 });
test("FilesOnly enables Send after attachment selection and submits the file identity", async () => {
  const app = await start();
  expect(app.enabled("label:Send")).toBe(false);
  await app.press("label:Attach files");
  await app.waitFor("photo.png");
  expect(app.enabled("label:Send")).toBe(true);
  await app.press("label:Send");
  await app.waitFor('Sent: [{"type":"attachment","id":"photo","name":"photo.png"}]');
});
test("FileLimit disables only Attach and removal restores it", async () => {
  const app = await start();
  await app.press("label:Attach files");
  expect(app.enabled("label:Attach files")).toBe(false);
  await app.type("id:composer:editor", "Hi");
  await app.keyboard.press("enter");
  await app.waitFor('Sent: [{"type":"attachment","id":"photo","name":"photo.png"},"Hi"]');
  expect(app.enabled("label:Attach files")).toBe(true);
  await app.press("label:Attach files");
  await app.press("label:Remove photo.png");
  expect(app.enabled("label:Attach files")).toBe(true);
});
test("NoFiles omits the attachment entry point while retaining normal text entry", async () => {
  const app = await start();
  await app.press("No files");
  expect(app.shows("label:Attach files")).toBe(false);
  await app.paste("id:composer:editor", { files: ["tests/fixtures/paste-pixel.png"] });
  try {
    await app.dropFiles("id:composer:editor", ["file:///example.png"]);
  } catch (error) {
    expect(String(error).includes("listens to `onFileDrop`")).toBe(true);
  }
  expect(app.value("id:composer:editor")).toBe("");
  expect(app.shows("example.png")).toBe(false);
  await app.paste("id:composer:editor", { text: "Plain text" });
  await app.keyboard.press("enter");
  await app.waitFor('Sent: ["Plain text"]');
});
