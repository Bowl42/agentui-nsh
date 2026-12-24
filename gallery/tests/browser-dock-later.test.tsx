// A split made after the browser mounts docks it (agentui follows its panes),
// and the docked bar keeps the app's actions at its end, in the bar's row.
import { test, open, expect } from "nsh/test";
test("a later split docks the browser and keeps its actions in the tab bar", async () => {
  using app = await open("./fixtures/browser-dock-later.tsx", { platform: "macos", width: 1200, height: 700 });
  expect(app.count("id:browser-dock")).toBe(0);
  await app.press("id:split");
  expect(app.count("id:browser-dock")).toBe(1);
  // On the Rust shell: AgentAppPanelExpand defaults to "Expand" (TSX had "Expand panel").
  const expand = app.layout("role:button[Expand]")!;
  const close = app.layout("role:button[Close Page b]")!;
  // In the bar's row (before, it wrapped under the tabs and was clipped).
  expect(Math.abs(expand.y + expand.height / 2 - (close.y + close.height / 2))).toBeLessThanOrEqual(4);
  expect(expand.x).toBeGreaterThan(close.x);
});
