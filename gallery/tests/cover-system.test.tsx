// Source InASystemRow reserves header chrome only when covering the complete host.
import { test, open, expect } from "nsh/test";
test("InASystemRow clears top and trailing system items without double-insetting a pane", async () => {
  const app = await open("./fixtures/cover-system.tsx", { platform: "macos", width: 390, height: 844 });
  await app.press("Open page");
  expect(app.layout("id:cover:header")!.y).toBe(24);
  const done = app.layout("Done")!;
  expect(done.x + done.width <= 390 - 96).toBe(true);
  await app.press("Done");
  await app.press("Use pane");
  await app.press("Open page");
  expect(app.layout("id:cover:header")!.y).toBe(80);
  const paneDone = app.layout("Done")!;
  expect(paneDone.x + paneDone.width > 390 - 96).toBe(true);
});
