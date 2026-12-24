// Verifies explicit caller-owned unread restoration with a real message scroller.
import { test, expect, open } from "nsh/test";
test("NewSinceLastVisit restores the first unseen turn and clears the count at the end", async () => {
  using app = await open("./fixtures/minimap-unread.tsx", { platform: "macos", width: 800, height: 600 });
  await app.waitUntil(() => Math.abs(app.layout("id:turn-7")!.y - app.layout("id:messages")!.y) < 2);
  expect(app.shows("text:New")).toBe(true);
  expect(app.shows("role:button[Scroll to end · 5 new]")).toBe(true);
  await app.press("role:button[Scroll to end · 5 new]");
  await app.waitUntil(() => app.accessibility("role:button[Turn 12]")?.selected === true);
  expect(app.shows("role:button[Scroll to end]")).toBe(true);
});
