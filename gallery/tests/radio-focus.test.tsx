// Confirm actual focus before testing native radio arrow behavior.
import { test, open, expect } from "nsh/test";
test("radio arrows select after Tab reaches the group", async () => {
  const app = await open("./fixtures/radio-focus.tsx", { platform: "macos", width: 640, height: 480 });
  for (let n = 0; n < 8 && app.viewStyle("id:basic")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:basic")?.opacity).toBe(0.75);
  await app.keyboard.press("down");
  expect(app.viewStyle("id:pro")?.opacity).toBe(0.75);
  expect(app.texts()).toContain("Selected: pro");
  await app.keyboard.press("up");
  expect(app.texts()).toContain("Selected: basic");
});
