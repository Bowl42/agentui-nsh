// Run explicitly with --target macos: the headless Input driver appends typed keys despite setSelection.
import { open, test, expect } from "nsh/test";
test("LiveInTheMiddle restores the macOS caret before the draft suffix", async () => {
  const app = await open("./fixtures/composer-live.tsx", { platform: "macos", width: 640, height: 480 });
  try {
    await app.screenshot("out/live-caret-platform.png");
  } catch (error) {
    if (!String(error).includes("a screenshot needs a real platform")) throw error;
    console.log("Native caret assertion requires --target macos; the headless input driver appends typed keys.");
    return;
  }
  await app.type("id:composer:editor", "hello world");
  for (let i = 0; i < 5; i++) await app.keyboard.press("left");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  expect(app.texts().join(" ").includes("hello Rename the helper")).toBe(true);
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === "hello Rename the helper to sendFile world");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("hello Rename the helper to sendFilex world");
});
