// SidebarWidth pointer assertions from agentui; native keyboard splitter parity remains pending.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids. agentui's edge
// stays while the sidebar is closed (its value 0; only a phone's sheet has none), and its sheet has
// no Close button (Escape closes it).
test("AgentApp SidebarWidth drags clamps and retains its width on reopen", async () => {
  const app = await open("./fixtures/shell-resize.tsx", { platform: "macos", width: 1200, height: 800 });
  expect(Math.abs(app.layout("id:agent-app-sidebar")!.width - 240)).toBeLessThan(2);
  expect(app.layout("role:button[app]")!.height).toBeGreaterThan(20);
  await app.type("label:Main draft", "Keep this draft");
  await app.drag("label:Sidebar width", { x: 64, y: 0 });
  expect(Math.abs(app.layout("id:agent-app-sidebar")!.width - 304)).toBeLessThan(2);
  expect(app.texts()).toContain("Saved width: 304");
  await app.drag("label:Sidebar width", { x: 700, y: 0 });
  expect(Math.abs(app.layout("id:agent-app-sidebar")!.width - 480)).toBeLessThan(2);
  await app.drag("label:Sidebar width", { x: -700, y: 0 });
  expect(Math.abs(app.layout("id:agent-app-sidebar")!.width - 208)).toBeLessThan(2);
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count("role:navigation[Projects and conversations]")).toBe(0);
  await app.press("role:button[Toggle Sidebar]");
  expect(Math.abs(app.layout("id:agent-app-sidebar")!.width - 208)).toBeLessThan(2);
  expect(app.value("label:Main draft")).toBe("Keep this draft");
});

test("AgentApp split keeps compact navigation sheet reachable", async () => {
  const app = await open("./fixtures/shell-resize.tsx", { platform: "macos", width: 1200, height: 800 });
  await app.type("label:Main draft", "Main stays mounted");
  await app.press("text:Compact layout");
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count("role:dialog")).toBe(1);
  expect(app.count("role:button[app]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(400);
  expect(app.count("role:dialog")).toBe(0);
  await app.press("text:Dock navigation");
  expect(app.value("label:Main draft")).toBe("Main stays mounted");
});
test("SidebarNarrower gives the desktop main 420pt and reduces navigation to 236pt", async () => {
  const app = await open("fixtures/sidebar-narrower.tsx", { platform: "macos", width: 720, height: 900 });
  expect(Math.round(app.layout("id:agent-app-sidebar")!.width)).toBe(236);
  expect(app.layout("role:group[Main]")!.width).toBeGreaterThanOrEqual(420);
  expect(app.count("role:dialog")).toBe(0);
  expect(app.count("role:button[app]")).toBe(1);
});
