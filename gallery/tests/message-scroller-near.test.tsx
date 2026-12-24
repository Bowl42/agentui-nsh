// agentui loads media once it comes within 400px of the viewport; MessageScrollerNear reports that per view.
import { test, open, expect } from "nsh/test";
const list = (s: string) => (s ? s.split(",").map((k) => +k.slice(1)) : []);
test("MessageScrollerNear reports views within the margin of the viewport, and leaving it", async () => {
  using app = await open("./fixtures/message-scroller-near.tsx", { platform: "macos", width: 600, height: 800 });
  await app.waitUntil(() => list(app.accessibility("id:near")!.name).includes(39));
  const atEnd = list(app.accessibility("id:near")!.name);
  // 600pt viewport + 400pt either side over 200pt rows: the last seven at most, nothing near the start.
  expect(Math.min(...atEnd)).toBeGreaterThanOrEqual(32);
  expect(list(app.accessibility("id:ever")!.name).every((i) => i >= 30)).toBe(true);
  await app.press("id:top");
  await app.waitUntil(() => list(app.accessibility("id:near")!.name).includes(0));
  const atStart = list(app.accessibility("id:near")!.name);
  expect(Math.max(...atStart)).toBeLessThanOrEqual(7);
  expect(atStart).not.toContain(39);
});
test("MessageScrollerNear watches views far apart in one long row, and is near at once outside a scroller", async () => {
  using app = await open("./fixtures/message-scroller-near-long.tsx", { platform: "macos", width: 600, height: 800 });
  await app.waitUntil(() => app.accessibility("id:near")!.name === "first,outside");
  await app.press("id:end");
  await app.waitUntil(() => app.accessibility("id:near")!.name === "last,outside");
});
