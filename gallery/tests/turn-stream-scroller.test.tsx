// Replays untouched immutable updates inside the shared native conversation scroller.
import { expect, open, test } from "nsh/test";
test("StreamedInScroller folds untouched work without moving the final answer", async () => {
  using app = await open("./fixtures/turn-stream-scroller.tsx", { platform: "macos", width: 720, height: 800 });
  for (let n = 0; n < 2; n++) {
    await app.press("Next");
    expect(app.accessibility("id:stream:work")?.expanded).toBe(true);
    expect(app.accessibility("id:read:run")?.expanded).toBe(false);
  }
  await app.waitFor("id:stream-answer");
  await app.wait(300);
  const bottom = () => {
    const a = app.layout("id:stream-answer")!,
      v = app.layout("id:stream-scroller")!;
    return a.y + a.height - v.y - v.height;
  };
  const before = bottom();
  await app.press("Next");
  await app.waitUntil(() => app.accessibility("id:stream:work")?.expanded === false);
  await app.wait(300);
  expect(Math.abs(bottom() - before)).toBeLessThan(1);
  expect(app.accessibility("id:stream:work")?.name).toBe("Worked for 6m 12s");
});
