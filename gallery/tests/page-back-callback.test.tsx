// agentui's page back is one start-aligned link, whether it carries an href or only a callback.
import { test, open, expect } from "nsh/test";
test("a callback back link sits at the page's start edge, like an href one", async () => {
  using app = await open("./fixtures/page-back-callback.tsx", { platform: "macos", width: 960, height: 500 });
  const back = app.layout("role:button[Network]")!;
  const title = app.layout("text:Pair a device")!;
  expect(back.x).toBeLessThanOrEqual(title.x);
  expect(back.width).toBeLessThan(160);
  await app.press("role:button[Network]");
  await app.waitUntil(() => app.storage().back === "1");
});
