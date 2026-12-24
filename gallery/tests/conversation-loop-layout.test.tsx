// The conversation owns scrolling; its composer stays at the viewport's lower edge.
import { test, open, expect } from "nsh/test";
test("conversation composer is pinned below a flexible scroller", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 900, height: 760 });
  await app.setViewport(900, 760);
  await app.press("id:page:conversation-loop");
  const composer = app.layout("id:loop-composer")!;
  expect(composer.y + composer.height).toBe(736);
  const scroller = app.layout("id:loop-scroller")!;
  expect(scroller.y + scroller.height).toBeLessThan(composer.y);
  expect(scroller.height).toBeGreaterThan(400);
});
