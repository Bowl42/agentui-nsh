// A caller that rebuilds equal actions on a timer keeps the buttons pressable
// after the page scrolls (rows were remade on every tick and lost their views).
import { test, open, expect } from "nsh/test";
test("AgentRequest keeps rebuilt action buttons pressable after scrolling", async () => {
  using app = await open("./fixtures/request-rebuilt-actions.tsx", { platform: "macos", width: 1100, height: 760 });
  await app.waitUntil(() => app.storage().ticked === "yes");
  await app.scroll("id:pair-device", 700);
  await app.press("role:button[Allow]");
  expect(app.storage().answered).toBe("allow");
});
