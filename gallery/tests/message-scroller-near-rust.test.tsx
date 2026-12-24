// MessageScrollerNear's tests on the Rust scroller (its TSX face): the same fixtures with the
// gallery's agentui-nsh/ui, whose MessageScroller, MessageScrollerNear and Button are Rust's.
import { test, open, expect } from "nsh/test";
const list = (s: string) => (s ? s.split(",").map((k) => +k.slice(1)) : []);
test("Rust MessageScrollerNear reports views within the margin of the viewport, and leaving it", async () => {
  using app = await open("./fixtures/message-scroller-near-rust.tsx", { platform: "macos", width: 600, height: 800 });
  await app.waitUntil(() => list(app.accessibility("id:near")!.name).includes(39));
  const atEnd = list(app.accessibility("id:near")!.name);
  expect(Math.min(...atEnd)).toBeGreaterThanOrEqual(32);
  expect(list(app.accessibility("id:ever")!.name).every((i) => i >= 30)).toBe(true);
  await app.press("id:top");
  await app.waitUntil(() => list(app.accessibility("id:near")!.name).includes(0));
  const atStart = list(app.accessibility("id:near")!.name);
  expect(Math.max(...atStart)).toBeLessThanOrEqual(7);
  expect(atStart).not.toContain(39);
});
test("Rust MessageScrollerNear watches views far apart in one long row, and is near at once outside a scroller", async () => {
  using app = await open("./fixtures/message-scroller-near-long-rust.tsx", {
    platform: "macos",
    width: 600,
    height: 800,
  });
  await app.waitUntil(() => app.accessibility("id:near")!.name === "first,outside");
  await app.press("id:end");
  await app.waitUntil(() => app.accessibility("id:near")!.name === "last,outside");
});
