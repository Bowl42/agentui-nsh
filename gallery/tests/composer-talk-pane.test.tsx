// Source pane geometry and upward transcript growth are native layout assertions.
import { open, test, expect } from "nsh/test";
test("HoldToTalkInAPane dims the window and centers its arc and targets over the pane", async () => {
  const app = await open("./fixtures/composer-talk-pane.tsx", {
    platform: "macos",
    width: 900,
    height: 760,
    clock: {},
  });
  const overlay = app.layout("id:hold:overlay")!,
    shape = app.layout("id:hold:shape")!;
  expect([overlay.x, overlay.y, overlay.width, overlay.height]).toEqual([0, 0, 900, 760]);
  expect(Math.round(shape.x + shape.width / 2)).toBe(600);
  expect(shape.x).toBeLessThan(0);
  expect(shape.x + shape.width).toBeGreaterThan(900);
  const cancel = app.layout("id:hold:cancel")!,
    edit = app.layout("id:hold:edit")!,
    words = app.layout("id:hold:words")!;
  expect(Math.round((cancel.x + edit.x + edit.width) / 2)).toBe(600);
  expect(Math.abs(words.x + words.width / 2 - 600)).toBeLessThanOrEqual(1);
  await app.clock!.runFor(650);
  await app.waitUntil(() => app.layout("id:hold:words")!.height > words.height);
  expect(app.layout("id:hold:cancel")!.y).toBe(cancel.y);
  expect(app.layout("id:hold:words")!.y).toBeLessThan(words.y);
});
