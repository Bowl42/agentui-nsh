// Rich dictation preserves native selection and returns typing focus.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-rich-dictation.tsx", { platform: "macos", width: 640, height: 480 });
test("rich dictation replaces selected text and returns focus", async () => {
  const app = await start();
  await app.type("id:composer:editor", "old draft");
  await app.keyboard.press("mod+a");
  await app.press("label:Voice input");
  await app.waitFor("Listening…");
  await app.press("Done");
  await app.waitFor("label:Voice input");
  await app.keyboard.press("x");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: check acmex");
});
test("FocusAfterCancel preserves the rich draft and caret", async () => {
  const app = await start();
  await app.type("id:composer:editor", "keep draft");
  await app.press("label:Voice input");
  await app.waitFor("Listening…");
  await app.press("label:Cancel recording");
  await app.keyboard.press("x");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: keep draftx");
  expect(app.texts()).toContain("Cancelled: 1");
});

test("rich dictation retains mention identity outside its insertion", async () => {
  const app = await start();
  await app.type("id:composer:editor", "@app");
  await app.keyboard.press("enter");
  await app.press("label:Voice input");
  await app.waitFor("Listening…");
  await app.press("Done");
  await app.waitFor("label:Voice input");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: app.ts check acme");
});
