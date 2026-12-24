// agentui's AgentApp shows the app's sidebar, wherever it is: a JS app's too.
import { test, open, expect } from "nsh/test";
test("AgentApp shows a JS app's sidebar beside the main area", async () => {
  using app = await open("./fixtures/shell-sidebar-js.tsx", { platform: "macos", width: 1280, height: 800 });
  await app.waitFor("id:agent-app");
  expect(app.windowIds()).toEqual(["shell-sidebar-js"]);
  expect(app.layout("id:agent-app")!.width).toBe(1280);
  await app.waitFor("id:nav");
  const nav = app.layout("id:nav")!;
  const main = app.layout("id:agent-app-main")!;
  expect(nav.x + nav.width <= main.x + 1).toBe(true);
});
test("folded, AgentApp's rail button opens a JS app's sidebar as a sheet", async () => {
  using app = await open("./fixtures/shell-sidebar-js.tsx", { platform: "macos", width: 800, height: 800 });
  await app.waitFor("id:agent-app");
  expect(app.windowIds()).toEqual(["shell-sidebar-js"]);
  expect(app.layout("id:agent-app")!.width).toBe(800);
  await app.waitFor("id:agent-app-rail");
  expect(app.shows("id:nav")).toBe(false);
  await app.press("id:agent-app-rail >> role:button[Toggle Sidebar]");
  await app.waitFor("id:nav");
  expect(app.shows("Projects")).toBe(true);
});
