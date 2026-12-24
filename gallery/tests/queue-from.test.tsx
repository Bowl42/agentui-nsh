// Source From keeps a sender before shelf text, and above it in the manager.
import { open, test, expect } from "nsh/test";
test("From preserves sender links and descriptions while reserving text width", async () => {
  const app = await open("./fixtures/queue-from.tsx", { platform: "macos", width: 640, height: 480 });
  const row = app.layout("id:queue:review")!,
    from = app.layout("id:queue:from:review")!,
    words = app.layout("id:queue:text:review")!;
  expect(from.width <= row.width / 3 + 1).toBe(true);
  expect(from.x + from.width <= words.x).toBe(true);
  expect(words.width > row.width / 3).toBe(true);
  expect(app.accessibility("label:Edit")?.description).toBe(
    "Review agent in another session with a long name Please check the sample before tagging",
  );
  await app.press("role:link");
  await app.waitFor("Sender opened");
  await app.press("Manage queue");
  await app.waitFor("id:queue:manager:review");
  const above = app.layout("id:queue:manager:from:review")!,
    body = app.layout("id:queue:text:manager:review")!;
  expect(above.y + above.height <= body.y).toBe(true);
  expect(app.count("role:link") > 0).toBe(true);
  await app.keyboard.press("escape");
});
