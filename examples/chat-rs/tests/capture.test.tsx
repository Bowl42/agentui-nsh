// Drives the pure-Rust chat app root (`open("..")`, zero JS in the app) and
// saves macOS light/dark screenshots to git-ignored `out/`.
import { expect, open, test } from "nsh/test";

test("pure-Rust chat app renders shell, conversation, and composer", async () => {
  using app = await open("..", { platform: "macos", width: 1080, height: 720 });
  expect(app.texts()).toContain("Audit build script");
  expect(app.texts()).toContain("Check why linux-box builds take twice as long as local runs.");

  try {
    await app.setColorScheme("light");
    await app.screenshot("out/chat-rs-light.png");
    await app.setColorScheme("dark");
    await app.screenshot("out/chat-rs-dark.png");
  } catch (error) {
    if (!String(error).includes("a screenshot needs a real platform")) throw error;
  }

  await app.type("id:chat-composer:editor", "Run the smoke check");
  await app.press("id:chat-composer:submit");
  await app.waitFor("text:Run the smoke check");
});
