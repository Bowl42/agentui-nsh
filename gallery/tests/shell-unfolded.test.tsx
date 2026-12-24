// Source unfolded navigation opens after the rail without resizing the underlying main card.
import { test, open, expect } from "nsh/test";
test("Unfolded sidebar sheet starts after the retained rail and preserves main width", async () => {
  const app = await open("fixtures/shell-unfolded.tsx", { platform: "macos", width: 690, height: 880 });
  const main = app.layout("role:group[Main]")!;
  expect(main.x).toBe(48);
  expect(main.width).toBe(634);
  // agentui's rail column holds the sidebar's button before its `<nav>` of areas (RailControls).
  await app.press("id:agent-app-rail >> role:button[Toggle Sidebar]");
  expect(app.layout("role:navigation[Projects and conversations]")!.x).toBe(48);
  expect(app.layout("role:group[Main]")!.width).toBe(main.width);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog[Projects and conversations]")).toBe(0);
});
