// Changes story subset: caller-owned file selection, Keep all and reopening the retained docked pane.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's AgentAppPanelClose defaults to "Close" (TSX had "Close panel").
test("Changes selects a file and retains its keep result across pane reopening", async () => {
  const app = await open("fixtures/shell-changes-screen.tsx", { platform: "macos", width: 1280, height: 900 });
  await app.press("role:group[Changed files] >> role:button[package.json]");
  expect(app.count("role:group[Selected file: package.json]")).toBe(1);
  await app.press("role:button[Keep all]");
  expect(app.texts()).toContain("All changes kept");
  await app.press("role:button[Close]");
  await app.press("role:button[Changes]");
  expect(app.count("role:group[Selected file: package.json]")).toBe(1);
  expect(app.texts()).toContain("All changes kept");
});
