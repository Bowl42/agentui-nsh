// agentui's header and panel bar under a titlebar: their actions are in the titlebar's row
// (agentui's portal), pressable there, none in the main area or the panel.
import { test, open, expect } from "nsh/test";
test("AgentApp's titlebar holds the header's and the panel's actions, which take presses", async () => {
  using app = await open("./fixtures/shell-titlebar-actions.tsx", { platform: "macos", width: 1280, height: 800 });
  await app.waitFor("id:agent-app-titlebar >> role:button[Share]");
  expect(app.shows("id:agent-app-main >> role:button[Share]")).toBe(false);
  await app.press("id:agent-app-titlebar >> role:button[Share]");
  await app.waitFor("Share");
  // The panel's trigger, among the header's actions, opens the panel; its bar goes up.
  await app.press("id:agent-app-titlebar >> role:button[Files]");
  await app.waitFor("id:files");
  await app.waitFor("id:agent-app-titlebar-panel >> role:button[Refresh]");
  expect(app.shows("id:agent-app-panel >> role:button[Refresh]")).toBe(false);
  await app.press("id:agent-app-titlebar-panel >> role:button[Refresh]");
  await app.waitFor("Refresh");
});
