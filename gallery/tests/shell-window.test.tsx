// Native Window and TitleBar integration adapted from the shell's window-control and inset stories.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
test("AgentApp titlebar reserves its row and shares horizontal system insets", async () => {
  const app = await open("./fixtures/shell-window.tsx", { platform: "macos", width: 900, height: 600 });
  expect(app.count("id:agent-app-titlebar >> id:agent-app-header")).toBe(1);
  expect(app.count("role:group[Main] >> id:agent-app-header")).toBe(0);
  const bar = app.layout("id:agent-app-titlebar")!;
  const main = app.layout("role:group[Main]")!;
  const back = app.layout("role:button[Back]")!;
  // agentui has no status row: the fixture's result is in the main area.
  const status = app.layout("role:group[Main] >> text:Ready")!;
  expect(bar.height >= 40).toBe(true);
  expect(main.y >= bar.y + bar.height).toBe(true);
  expect(back.x >= 80).toBe(true);
  expect(status.y >= main.y).toBe(true);
  await app.press("role:button[Back]");
  expect(app.count("text:Back selected")).toBe(1);
});
