// Measures source BesideAMessage height and end alignment against the actual user bubble.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
test("BesideAMessage keeps the one-line bubble height and end edge", async () => {
  using app = await open("./fixtures/skeleton-message.tsx", { platform: "macos", width: 752, height: 700 });
  await app.waitUntil(() => app.viewStyle("id:skeleton")?.opacity === 1);
  const message = app.layout("id:message")!;
  const bubble = app.layout("id:skeleton:bubble")!;
  expect(bubble.height).toBe(message.height);
  expect(Math.abs(bubble.x + bubble.width - message.x - message.width)).toBeLessThanOrEqual(1);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.wait(200);
      await app.screenshot(`out/skeleton-layouts-conversation-${scheme}.png`);
    }
});
