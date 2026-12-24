// Quote atoms retain full source text behind a compact first-line label.
import { open, test, expect } from "nsh/test";
test("QuoteChip selects opens and removes a quote while retaining its plain serialization", async () => {
  const app = await open("./fixtures/composer-quote.tsx", { platform: "macos", width: 720, height: 500 });
  expect(app.texts()).toContain("> The build is green.\n> All 42 tests pass.\n\nWhy?");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  for (let i = 0; i < 4; i++) await app.keyboard.press("left");
  await app.keyboard.press("backspace");
  await app.waitFor("role:button[Open]");
  expect(app.shows("Answer")).toBe(true);
  expect(app.texts()).toContain("The build is green.\nAll 42 tests pass.");
  await app.keyboard.press("enter");
  await app.waitFor("Opened: Answer");
  await app.keyboard.press("backspace");
  await app.waitFor('Draft: ["Why?"]');
});
