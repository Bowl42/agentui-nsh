// Live dictation preserves the source text metrics and insertion position.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-live.tsx", { platform: "macos", width: 640, height: 480 });
const words = "Rename the helper to sendFile";
test("Live aligns the meter with editor-sized words and Done retains them", async () => {
  const app = await start();
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.spanStyle("text:Rename the helper")?.fontSize).toBe(16);
  expect(app.spanStyle("text:Rename the helper")?.lineHeight).toBe(24);
  const live = app.layout("id:composer:live")!,
    dot = app.layout("id:composer:recording:dot")!;
  expect(dot.x - live.x).toBe(12);
  expect(app.spanStyle("text:to sendFile")?.color === app.spanStyle("text:Rename the helper")?.color).toBe(false);
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.value("id:composer:editor") === words);
});
test("LiveInADraft displays a read-only combined line and restores its caret", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.texts().join(" ").includes("hello world Rename the helper")).toBe(true);
  expect(app.shows("id:composer:editor")).toBe(false);
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === `hello world ${words}`);
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe(`hello world ${words}x`);
});
test("LiveInTheMiddle shows both sides and leaves the caret before the suffix", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  await app.keyboard.press("ctrl+3");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.texts().join(" ").includes("hello Rename the helper")).toBe(true);
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === `hello ${words} world`);
  // Mid-string native caret typing is checked separately by composer-live-caret.test.tsx.
});
test("LiveOverASelection replaces selected text in the preview and final draft", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  await app.keyboard.press("ctrl+4");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.texts().join(" ").includes("world")).toBe(false);
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === `hello ${words}`);
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe(`hello ${words}x`);
});
test("LiveBesideJapanese adds no artificial separator before recognized words", async () => {
  const app = await start();
  await app.type("id:composer:editor", "ファイル名を");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.texts().join(" ").includes("ファイル名をRename the helper")).toBe(true);
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === `ファイル名を${words}`);
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe(`ファイル名を${words}x`);
});
