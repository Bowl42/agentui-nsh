// Covers growth and programmatic movement without relinquishing agentui's follow latch.
import { expect, open, test } from "nsh/test";
test("programmatic upward movement preserves follow until a user scrolls toward the start", async () => {
  const app = await open("./fixtures/follow-intent.tsx", { width: 900, height: 700 });
  await app.press("Programmatic up");
  expect(app.texts()).toContain("Following");
  await app.press("Grow");
  const end = app.layout("id:end")!;
  const viewport = app.layout("id:viewport")!;
  expect(Math.abs(end.y + end.height - viewport.y - viewport.height)).toBeLessThan(1.5);
  await app.scroll("id:viewport", -500);
  expect(app.texts()).toContain("Reading");
  await app.press("Grow");
  expect(app.texts()).toContain("Reading");
  await app.press("End");
  expect(app.texts()).toContain("Following");
});
