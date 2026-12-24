// Request replacement preserves approval priority and hands the keyboard to the next card.
import { open, test, expect } from "nsh/test";
test("SeveralWaiting advances approvals before the question and focuses each replacement", async () => {
  const app = await open("./fixtures/composer-takeover-waiting.tsx", { platform: "macos", width: 700, height: 600 });
  await app.waitFor("3 waiting");
  expect(app.count("role:group")).toBe(1);
  expect(app.shows("Chat instead")).toBe(false);
  await app.press("Allow once");
  await app.waitFor("2 waiting");
  await app.waitFor("Focus publish");
  expect(app.shows("npm run publish:preview")).toBe(true);
  await app.keyboard.press("escape");
  await app.waitFor("Needs your approval");
  await app.waitFor("Focus release");
  await app.keyboard.press("enter");
  await app.waitFor("A question for you");
  await app.waitFor("Focus question");
  expect(app.shows("Chat instead")).toBe(true);
  expect(app.shows("Denied npm run publish:preview")).toBe(true);
});
