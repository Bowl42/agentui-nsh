// Source LongGroup checks the last keyboard-highlighted row against the fixed footer.
import { test, open, expect } from "nsh/test";
test("LongGroup keeps the last keyboard row above the pane footer", async () => {
  const app = await open("fixtures/model-picker-long-group.tsx", { platform: "macos", width: 800, height: 640 });
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  await app.keyboard.press("ArrowDown");
  await app.keyboard.press("End");
  await app.waitFor("id:model-name:extra-23");
  const row = app.layout("id:model-name:extra-23")!;
  const foot = app.layout("id:model-picker:pane-foot")!;
  expect(row.y + row.height).toBeLessThan(foot.y + 1);
  await app.keyboard.press("enter");
  await app.waitFor("text:model:extra-23");
});
