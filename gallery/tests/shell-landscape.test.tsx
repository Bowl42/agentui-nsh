// Source landscape plays fold navigation for a beside pane, restoring its choice on close.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-sidebar`, `-panel`, `-main-panel`,
// `-panel-bar`, `-panel-sheet`, `-sidebar-bar`, `-rail`) and default labels (`Expand`, `Collapse`,
// `Close`); agentui's rail column holds Toggle Sidebar before `<nav aria-label="Areas">`.
import { isHeadless } from "./target";
const tabletTest = (await isHeadless()) ? test : test.skip;
for (const height of [640, 768])
  tabletTest(`Landscape ${height} folds navigation for Files and restores it without losing the draft`, async () => {
    const app = await open("fixtures/shell-landscape.tsx", {
      platform: "ios",
      width: 1024,
      height,
      modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
    });
    expect(app.layout("id:agent-app-sidebar")!.width).toBeGreaterThan(200);
    const area = app.layout("role:navigation[Areas] >> role:button[Projects]")!;
    const initialHeader = app.layout("id:agent-app-header")!;
    const topbar = app.layout("id:agent-app-sidebar-bar")!;
    expect(Math.abs(topbar.y + topbar.height / 2 - initialHeader.y - initialHeader.height / 2)).toBeLessThanOrEqual(1);
    expect(Math.abs(area.y + area.height / 2 - initialHeader.y - initialHeader.height / 2)).toBeLessThanOrEqual(1);
    await app.type("id:landscape-draft", "Keep this draft");
    await app.press("role:button[Files]");
    expect(app.count("role:dialog")).toBe(0);
    expect(app.layout("id:agent-app-sidebar")).toBe(null);
    expect(app.layout("id:agent-app-main-panel")!.width).toBeGreaterThanOrEqual(600);
    const toggle = app.layout("id:agent-app-rail >> role:button[Toggle Sidebar]")!;
    expect(Math.min(toggle.width, toggle.height)).toBeGreaterThanOrEqual(44);
    expect(Math.abs(toggle.y + toggle.height / 2 - initialHeader.y - initialHeader.height / 2)).toBeLessThanOrEqual(1);
    const header = app.layout("id:agent-app-header")!,
      bar = app.layout("id:agent-app-panel-bar")!;
    expect(Math.abs(header.y + header.height / 2 - bar.y - bar.height / 2)).toBeLessThanOrEqual(1);
    await app.press("role:button[Close]");
    expect(app.layout("id:agent-app-sidebar")!.width).toBeGreaterThan(200);
    expect(app.value("id:landscape-draft")).toBe("Keep this draft");
  });
tabletTest("TabletPanelExpand fills the window and restores its compact size after close", async () => {
  const app = await open("fixtures/shell-landscape.tsx", {
    platform: "ios",
    width: 768,
    height: 1024,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  await app.press("role:button[Files]");
  const bar = () => app.layout("role:dialog[Files] >> id:agent-app-panel-bar")!;
  expect(bar().x).toBe(312);
  expect(bar().y).toBe(8);
  expect(bar().width).toBe(448);
  await app.press("role:button[Expand]");
  expect(bar().x).toBe(0);
  expect(bar().y).toBe(0);
  expect(bar().width).toBe(768);
  expect(app.count("id:agent-app-main-panel")).toBe(1);
  await app.press("role:button[Collapse]");
  expect(bar().width).toBe(448);
  await app.press("role:button[Expand]");
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.press("role:button[Files]");
  expect(bar().width).toBe(448);
  expect(app.count("role:button[Expand]")).toBe(1);
});
tabletTest("Unfolded keeps the 634 point main column beneath inset navigation and pane sheets", async () => {
  const app = await open("fixtures/shell-landscape.tsx", {
    platform: "ios",
    width: 690,
    height: 880,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  expect(app.layout("role:group[Main]")!.width).toBe(634);
  expect(app.count("id:agent-app-header >> role:button[Toggle Sidebar]")).toBe(0);
  await app.press("id:agent-app-rail >> role:button[Toggle Sidebar]");
  expect(app.layout("role:navigation[Projects and conversations]")!.x).toBe(48);
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.press("role:button[Files]");
  const pane = app.layout("role:dialog[Files] >> id:agent-app-panel-sheet")!;
  expect(pane.x + pane.width).toBe(682);
  expect(pane.width).toBe(448);
  expect(pane.y).toBe(8);
  expect(pane.height).toBe(864);
  expect(app.layout("role:group[Main]")!.width).toBe(634);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
});
tabletTest("UnfoldedLandscape keeps the narrow sidebar beside a 608 point main under its pane sheet", async () => {
  const app = await open("fixtures/shell-landscape.tsx", {
    platform: "ios",
    width: 880,
    height: 690,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  await app.press("role:button[Files]");
  const pane = app.layout("role:dialog[Files] >> id:agent-app-panel-sheet")!;
  expect(pane.x + pane.width).toBe(872);
  expect(pane.width).toBe(448);
  expect(pane.y).toBe(8);
  expect(pane.height).toBe(674);
  expect(app.layout("role:group[Main]")!.width).toBe(608);
  // agentui shrinks the sidebar smoothly (`min(268, available) = 216`), rather than snapping to 208.
  expect(app.layout("id:agent-app-sidebar")!.width).toBe(216);
  expect(app.count("id:agent-app-panel")).toBe(0);
});
tabletTest("Tablet keeps rail and header actions touch sized before opening its inset pane", async () => {
  const app = await open("fixtures/shell-landscape.tsx", {
    platform: "ios",
    width: 768,
    height: 1024,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  const toggle = app.layout("id:agent-app-rail >> role:button[Toggle Sidebar]")!;
  const header = app.layout("id:agent-app-header")!;
  expect(Math.abs(toggle.y + toggle.height / 2 - header.y - header.height / 2)).toBeLessThanOrEqual(1);
  for (const selector of [
    "role:navigation[Areas] >> role:button[Projects]",
    "id:agent-app-rail >> role:button[Toggle Sidebar]",
    "role:button[Files]",
  ]) {
    const b = app.layout(selector)!;
    expect(Math.min(b.width, b.height)).toBeGreaterThanOrEqual(44);
  }
  await app.press("id:agent-app-rail >> role:button[Toggle Sidebar]");
  expect(app.layout("role:navigation[Projects and conversations]")!.x).toBe(48);
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.press("role:button[Files]");
  const pane = app.layout("role:dialog[Files] >> id:agent-app-panel-sheet")!;
  expect(pane.width).toBe(448);
  expect(pane.x + pane.width).toBe(760);
  expect(pane.y).toBe(8);
  expect(pane.height).toBe(1008);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
});
