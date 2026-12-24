// Source Phone play: a below-row menu, navigation dismissal, and one browser close action.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's row accessible name joins title and status with a space
// ("A quick question Unread"), part name is `agent-app-header`, and panel close defaults to "Close".
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("Phone places row menus below their action and closes navigation after selection", async () => {
  const app = await open("fixtures/shell-phone-flow.tsx", { platform: "ios", width: 390, height: 844 });
  expect(app.count("role:navigation[Projects and conversations]")).toBe(0);
  await app.press("role:button[Toggle Sidebar]");
  const more = app.layout("role:button[More for A quick question]")!;
  await app.press("role:button[More for A quick question]");
  expect(app.layout("role:menu")!.y).toBeGreaterThanOrEqual(more.y + more.height);
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.press("role:link[A quick question Unread]");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
  expect(app.count("id:agent-app-header >> text:A quick question")).toBe(1);
  await app.press("role:button[Browser]");
  expect(app.count("text:app.ts")).toBeGreaterThan(0);
  expect(app.count("role:button[Close]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
});
