// Source ClearOfTheComposer plus reopening through the nested trigger after committing.
import { test, open, expect } from "nsh/test";
test("ClearOfTheComposer leaves eight points above the frame and restores trigger activation", async () => {
  const app = await open("./fixtures/composer-select-boundary.tsx", { platform: "macos", width: 640, height: 640 });
  await app.press("id:boundary-choice");
  await app.waitFor("role:option[Agent]");
  const popup = app.layout("id:boundary-choice:content")!;
  // agentui's composition: the select in a composer's toolbar, its popup the list's own
  // surface.
  expect(Math.round(app.layout("id:composer:frame")!.y - popup.y - popup.height)).toBe(8);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: plan");
  await app.waitUntil(() => app.count("role:option") === 0);
  await app.keyboard.press("space");
  await app.waitFor("role:option[Plan]");
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:option") === 0);
});
