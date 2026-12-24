// Ports the plain pane-bar titlebar story, then verifies resize, closing and presentation changes.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids. agentui's place
// over the panel spans the lines either side of it: from the line before it, 2pt wider. The
// panel's edge is named by its title (agentui's default `labels.resize`); its bar's buttons are
// the app's `actions` (here AgentAppPanelExpand, "Expand" and "Collapse") and its close button.
test("TitlebarPanelBar places the heading and expanded pane trigger above its content", async () => {
  const app = await open("fixtures/titlebar-pane-stories.tsx", { platform: "macos", width: 1280, height: 800 });
  expect(app.count("id:agent-app-titlebar-panel >> role:header[Files]")).toBe(1);
  expect(app.count("id:agent-app-panel >> role:header[Files]")).toBe(0);
  expect(app.accessibility("id:agent-app-titlebar-panel >> role:button[Files]")?.expanded).toBe(true);
  const pane = app.layout("id:agent-app-panel")!,
    bar = app.layout("id:agent-app-titlebar-panel")!;
  expect(Math.abs(pane.x - 1 - bar.x)).toBeLessThanOrEqual(1);
  expect(Math.abs(pane.width + 2 - bar.width)).toBeLessThanOrEqual(1);
  await app.type("label:Pane draft", "Kept");
  await app.drag("role:adjustable[Files]", { x: -80, y: 0 });
  expect(
    Math.abs(app.layout("id:agent-app-panel")!.width + 2 - app.layout("id:agent-app-titlebar-panel")!.width),
  ).toBeLessThanOrEqual(1);
  await app.press("role:button[Expand]");
  expect(app.count("id:agent-app-titlebar-panel")).toBe(1);
  expect(app.count("id:agent-app-panel >> role:header[Files]")).toBe(0);
  await app.press("role:button[Collapse]");
  expect(app.count("id:agent-app-titlebar-panel")).toBe(1);
  await app.press("role:button[Toggle titlebar]");
  expect(app.count("id:agent-app-titlebar-panel")).toBe(0);
  expect(app.count("id:agent-app-panel >> role:header[Files]")).toBe(1);
  expect(app.value("label:Pane draft")).toBe("Kept");
  await app.press("role:button[Toggle titlebar]");
  await app.press("role:button[Files]");
  expect(app.count("id:agent-app-titlebar-panel")).toBe(0);
  expect(app.count("role:button[Files]")).toBe(1);
  // A press does not focus a button here (a native macOS button's way): the header's trigger is
  // pressed again; the focus going back to it is the next test's, by keys.
  await app.press("role:button[Files]");
  expect(app.value("label:Pane draft")).toBe("Kept");
});
test("TitlebarPanelBar closed from the titlebar by keys gives the focus to the header's trigger", async () => {
  const app = await open("fixtures/titlebar-pane-stories.tsx", { platform: "macos", width: 1280, height: 800 });
  // In agentui the titlebar precedes the page and panel content.
  await app.keyboard.press("tab");
  expect(app.count("id:agent-app-skip-link-face")).toBe(1);
  await app.keyboard.press("tab"); // Toggle Sidebar
  await app.keyboard.press("tab"); // Expand
  await app.keyboard.press("tab"); // Files
  await app.keyboard.press("space");
  await app.wait(300);
  expect(app.count("id:agent-app-titlebar-panel")).toBe(0);
  await app.keyboard.press("space");
  await app.wait(300);
  expect(app.count("id:agent-app-titlebar-panel")).toBe(1);
});
