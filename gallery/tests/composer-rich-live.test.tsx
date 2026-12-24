// Live rich previews retain atoms and never mutate the controlled draft before Done.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-rich-live.tsx", { platform: "macos", width: 640, height: 480 });
const words = "Rename the helper to sendFile";
test("rich LiveInADraft previews without changing the draft and returns typing focus", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.shows("id:composer:editor")).toBe(false);
  expect(app.texts().join(" ").includes("hello world Rename the helper")).toBe(true);
  expect(app.spanStyle("text:to sendFile")?.color === app.spanStyle("text:Rename the helper")?.color).toBe(false);
  await app.press("Done");
  await app.waitFor(`text:hello world ${words}`);
  await app.keyboard.press("x");
  await app.keyboard.press("enter");
  await app.waitFor(`text:${JSON.stringify([`hello world ${words}x`])}`);
});
test("rich LiveInTheMiddle restores the caret before its suffix", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  for (let i = 0; i < 5; i++) await app.keyboard.press("left");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.texts().join(" ").includes("hello Rename the helper")).toBe(true);
  await app.press("Done");
  await app.waitFor(`text:hello ${words} world`);
  await app.keyboard.press("x");
  await app.keyboard.press("enter");
  await app.waitFor(`text:${JSON.stringify([`hello ${words}x world`])}`);
});
test("rich LiveOverASelection replaces only selected words", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  for (let i = 0; i < 5; i++) await app.keyboard.press("shift+left");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  await app.press("Done");
  await app.waitFor(`text:hello ${words}`);
});
test("rich live preview preserves mention identity and cancel commits nothing", async () => {
  const app = await start();
  await app.press("Mention draft");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.texts().join(" ").includes("@app.ts")).toBe(true);
  await app.press("Cancel recording");
  await app.keyboard.press("enter");
  await app.waitFor(
    `text:${JSON.stringify([{ type: "mention", id: "app", label: "app.ts", trigger: "@" }, " hello world"])}`,
  );
});
