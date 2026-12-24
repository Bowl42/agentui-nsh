// Source bubble disclosure and reaction-button contracts.
import { test, open, expect } from "nsh/test";
test("bubble disclosure exposes expanded state and reaction buttons act", async () => {
  const app = await open("./fixtures/display-stories.tsx", { platform: "macos", width: 640, height: 480 });
  expect(app.accessibility("id:more")?.expanded).toBe(false);
  await app.press("id:more");
  await app.wait(400);
  expect(app.accessibility("id:more")?.expanded).toBe(true);
  expect(app.shows("text:The menu needs its hover state.")).toBe(true);
  expect(app.accessibility("label:Reactions: thumbs up")?.name).toBe("Reactions: thumbs up");
  await app.press("role:button[Thumbs up]");
  expect(app.texts()).toContain("Actions: 1");
  await app.press("role:button[Quick reply]");
  expect(app.texts()).toContain("Actions: 2");
});
