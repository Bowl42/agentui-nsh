// Source TitlebarPanel puts one browser strip over the retained docked pane.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-titlebar`, `-panel`, `-header`,
// `-titlebar-panel`) and default labels (`Expand`, `Collapse`, `Close`) where the TSX library had its own.
// agentui's `foldForPanel` closes the sidebar when Preview opens, so expanding keeps the bar clear of
// `agent-app-titlebar-start` (Toggle Sidebar) and aligned to the panel's trailing edge.
test("TitlebarPanel aligns the live browser tabs with the docked pane and preserves selection", async () => {
  const app = await open("fixtures/shell-browser-titlebar.tsx", { platform: "macos", width: 1280, height: 900 });
  expect(app.count("id:agent-app-titlebar >> role:tablist")).toBe(1);
  expect(app.count("id:agent-app-panel >> role:tablist")).toBe(0);
  expect(app.count("role:button[Close]")).toBe(0);
  expect(app.count("id:agent-app-header >> role:button[Preview]")).toBe(0);
  expect(app.accessibility("role:button[Preview]")?.expanded).toBe(true);
  expect(app.layout("id:browser-bar")!.height).toBe(app.layout("id:agent-app-titlebar")!.height);
  const card = app.layout("id:agent-app-main")!;
  expect(card.x + card.width).toBe(1272);
  expect(card.y + card.height).toBe(892);
  const bar = app.layout("id:agent-app-titlebar-panel")!,
    pane = app.layout("id:agent-app-panel")!;
  expect(Math.abs(bar.x - pane.x)).toBeLessThanOrEqual(2);
  expect(Math.abs(bar.width - pane.width)).toBeLessThanOrEqual(2);
  await app.press("role:tab[app.ts]");
  expect(app.accessibility("role:tab[app.ts]")?.selected).toBe(true);
  await app.press("role:button[Expand]");
  expect(app.count("id:agent-app-titlebar >> role:tablist")).toBe(1);
  expect(app.count("id:agent-app-panel >> role:tablist")).toBe(0);
  expect(app.count("id:agent-app-header")).toBe(0);
  const expandedBar = app.layout("id:agent-app-titlebar-panel")!,
    expandedPane = app.layout("id:agent-app-panel")!,
    titlebarStart = app.layout("id:agent-app-titlebar-start")!;
  expect(expandedBar.x).toBeGreaterThanOrEqual(titlebarStart.x + titlebarStart.width);
  expect(Math.abs(expandedBar.x + expandedBar.width - (expandedPane.x + expandedPane.width))).toBeLessThanOrEqual(2);
  expect(app.accessibility("role:tab[app.ts]")?.selected).toBe(true);
  await app.press("role:button[Collapse]");
  expect(app.count("id:agent-app-titlebar >> role:tablist")).toBe(1);
  expect(app.accessibility("role:tab[app.ts]")?.selected).toBe(true);
  await app.press("role:button[Preview]");
  expect(app.count("id:agent-app-titlebar >> role:tablist")).toBe(0);
  await app.press("role:button[Preview]");
  expect(app.count("id:agent-app-titlebar >> role:tablist")).toBe(1);
  expect(app.accessibility("role:tab[app.ts]")?.selected).toBe(true);
});
test("TitlebarPanelSheet starts below the titlebar with an eight point lower inset", async () => {
  const app = await open("fixtures/shell-titlebar-sheet.tsx", { platform: "macos", width: 730, height: 720 });
  const titlebar = app.layout("id:agent-app-titlebar")!,
    browser = app.layout("role:dialog[Preview] >> id:browser")!;
  expect(browser.y).toBe(titlebar.y + titlebar.height + 8);
  expect(720 - browser.y - browser.height).toBe(8);
});
