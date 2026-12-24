// Source queue Default: app-owned Enter versus interrupt submission and fresh-row announcement.
import { test, open, expect } from "nsh/test";
test("Default queues Enter announces the new row and interrupts without another queue item", async () => {
  const app = await open("./fixtures/composer-queue.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("3 more");
  await app.type("id:composer:editor", "Check the example build");
  await app.keyboard.press("enter");
  await app.waitFor("Queued: Check the example build");
  expect(app.shows("id:queue:fresh:new-1")).toBe(true);
  expect(app.texts()).toContain("Order: one,two,three,four,new-1");
  await app.type("id:composer:editor", "Do this first");
  await app.keyboard.press("mod+enter");
  await app.waitFor("Sent now: Do this first");
  expect(app.texts()).toContain("Order: one,two,three,four,new-1");
  await app.waitUntil(() => !app.shows("id:queue:fresh:new-1"));
});
