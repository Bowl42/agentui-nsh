// Source ContextCost: the breakdown ends where the composer's Send column begins.
import { open, test, expect } from "nsh/test";
test("ContextCost ends the popup at Send and retains its compact action", async () => {
  const app = await open("./fixtures/composer-context-cost.tsx", { platform: "macos", width: 760, height: 700 });
  await app.press("id:context");
  await app.waitFor("Compact now");
  await app.waitUntil(() => {
    const popup = app.layout("role:dialog[Context]");
    const send = app.layout("id:composer:submit");
    // agentui's `inputGroupPopupEndOffset`: the popup ends where Send (the group's end column)
    // starts (the TSX library's ended 12 points before it).
    return !!popup && !!send && Math.abs(popup.x + popup.width - send.x) < 1;
  });
  expect(app.shows("Compact now")).toBe(true);
  await app.press("Compact now");
  await app.waitFor("Compacted");
  await app.keyboard.press("escape");
  await app.waitFor("Compact now", { state: "gone" });
  await app.keyboard.press("space");
  await app.waitFor("Compact now");
  await app.press("id:outside-context");
  await app.waitFor("Compact now", { state: "gone" });
});
