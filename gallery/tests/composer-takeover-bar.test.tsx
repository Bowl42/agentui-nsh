// agentui's takeover bar: 28pt, small muted status, small ghost actions,
// Stop led by a filled stop square.
import { test, open, expect } from "nsh/test";
test("takeover bar uses agentui's compact status and small actions", async () => {
  using app = await open("./fixtures/composer-takeover-bar.tsx", { platform: "macos", width: 800, height: 300 });
  const stop = app.layout("role:button[Stop]")!;
  const aside = app.layout("role:button[Chat instead]")!;
  const status = app.layout("text:Questions for you")!;
  expect(stop.height).toBe(28);
  expect(aside.height).toBe(28);
  expect(status.height).toBeLessThanOrEqual(16);
  expect(stop.y).toBeLessThan(app.layout("text:Pick a branch")!.y);
  await app.press("role:button[Stop]");
  expect(app.storage().stopped).toBe("yes");
});
