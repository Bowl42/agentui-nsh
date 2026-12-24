// Source history keyboard flow, including leaving recall on the first edit.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-history.tsx", { platform: "macos", width: 640, height: 480 });
test("History recalls newest first and announces older positions", async () => {
  const app = await start();
  await app.type("id:composer:editor", "");
  await app.keyboard.press("up");
  await app.waitUntil(() => app.value("id:composer:editor") === "Bump the version");
  await app.keyboard.press("up");
  await app.waitUntil(() => app.value("id:composer:editor") === "Run the checks");
  expect(app.shows("2 of 3 sent · ↓ newer · esc back to draft")).toBe(true);
});
test("HistoryBack restores the draft on Escape and keeps a recalled edit", async () => {
  const app = await start();
  await app.type("id:composer:editor", "");
  await app.keyboard.press("up");
  await app.keyboard.press("up");
  await app.keyboard.press("down");
  await app.waitUntil(() => app.value("id:composer:editor") === "Bump the version");
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.value("id:composer:editor") === "");
  await app.keyboard.press("up");
  await app.waitUntil(() => app.value("id:composer:editor") === "Bump the version");
  await app.keyboard.press("shift+1");
  expect(app.shows("1 of 3 sent · ↓ newer · esc back to draft")).toBe(false);
  expect(app.value("id:composer:editor")).toBe("Bump the version!");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: Bump the version!");
});
