// Locks immediate jump behavior for the source ReducedMotion story.
import { expect, open, test } from "nsh/test";
test("ReducedMotion reaches the end immediately after the jump control", async () => {
  const app = await open("./fixtures/scroller-controls.tsx", { width: 800, height: 600, reducedMotion: true });
  await app.waitFor("role:button[First message]");
  await app.press("role:button[First message]");
  await app.press("role:button[Latest message 3 queued · acme is waiting · a question needs an answer]");
  const viewport = app.layout("id:viewport")!;
  const last = app.layout("id:viewport:message:39")!;
  expect(Math.abs(last.y + last.height - viewport.y - viewport.height)).toBeLessThan(1.5);
});
