// Source book-list stories reserve a physical hinge between navigation and the conversation.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-sidebar`, `-panel`, `-main-panel`) and
// default labels (`Expand`, `Close`, resize label = panel title) where the TSX library had its own.
import { isHeadless } from "./target";
const foldTest = (await isHeadless()) ? test : test.skip;
foldTest(
  "Screens BookList dedicates the first display to navigation and keeps the main card beyond the hinge",
  async () => {
    const app = await open("fixtures/shell-thread-unfolded.tsx", {
      platform: "ios",
      width: 1102,
      height: 694,
      modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
      reservedRegions: [{ kind: "division", bounds: { origin: { x: 540, y: 0 }, size: { width: 22, height: 694 } } }],
    });
    const main = app.layout("role:group[Main]")!;
    expect(main.x).toBe(570);
    expect(main.x + main.width).toBe(1094);
    const row = app.layout("role:navigation[Projects and conversations] >> role:button[app]")!;
    expect(row.x + row.width).toBe(532);
    expect(app.count("role:button[Toggle Sidebar]")).toBe(0);
    await app.keyboard.press("ctrl+b");
    expect(app.layout("role:group[Main]")!.x).toBe(570);
  },
);
foldTest("TitlebarBook extends navigation to the second display while rows stop before the hinge", async () => {
  const app = await open("fixtures/shell-book-titlebar.tsx", {
    platform: "ios",
    width: 1114,
    height: 700,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
    reservedRegions: [{ kind: "division", bounds: { origin: { x: 540, y: 0 }, size: { width: 34, height: 700 } } }],
  });
  expect(app.count("role:button[Toggle Sidebar]")).toBe(0);
  expect(app.layout("role:group[Main]")!.x).toBe(574);
  const sidebar = app.layout("id:agent-app-sidebar")!;
  expect(sidebar.x + sidebar.width).toBe(574);
  const row = app.layout("role:navigation[Projects and conversations] >> role:button[app]")!;
  expect(row.x + row.width).toBe(531);
});
foldTest("Book keeps the pane on its own display with no expansion across the hinge", async () => {
  const app = await open("fixtures/shell-book-panel.tsx", {
    platform: "ios",
    width: 880,
    height: 690,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
    reservedRegions: [{ kind: "division", bounds: { origin: { x: 440, y: 0 }, size: { width: 0, height: 690 } } }],
  });
  const pane = app.layout("id:agent-app-panel")!;
  expect(pane.x).toBe(448);
  await app.drag("role:adjustable[Preview]", { x: -80, y: 0 });
  expect(app.layout("id:agent-app-panel")!.x).toBe(448);
  expect(pane.x + pane.width).toBe(872);
  expect(app.count("role:button[Expand]")).toBe(0);
  expect(app.count("role:dialog")).toBe(0);
  const main = app.layout("id:agent-app-main-panel")!;
  expect(main.x + main.width).toBe(432);
  await app.type("id:composer:editor", "Keep the book draft");
  await app.press("role:button[Close]");
  expect(app.value("id:composer:editor")).toBe("Keep the book draft");
  expect(app.layout("role:group[Main]")!.x).toBe(448);
  await app.press("role:button[Preview]");
  expect(app.layout("id:agent-app-panel")!.x).toBe(448);
  expect(app.value("id:composer:editor")).toBe("Keep the book draft");
});
