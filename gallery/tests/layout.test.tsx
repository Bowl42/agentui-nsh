// Native equivalents of source layout story assertions, including actual split drags.
import { test, open, expect } from "nsh/test";
async function page(id: string) {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press(`id:page:${id}`);
  return app;
}
for (const [id, ratio] of [
  ["widescreen", 16 / 9],
  ["ultrawide", 21 / 9],
  ["square", 1],
  ["portrait", 9 / 16],
] as const) {
  test(`AspectRatio ${id} preserves dimensions`, async () => {
    const app = await page("aspect-ratio");
    const box = app.layout(`id:${id}`)!;
    expect(Math.abs(box.width / box.height - ratio)).toBeLessThan(0.03);
  });
}
test("Resizable Default drags horizontal boundary", async () => {
  const app = await page("resizable");
  const before = app.layout("id:chats-pane")!.width;
  await app.drag("label:Resize chats", { x: 40, y: 0 });
  expect(app.layout("id:chats-pane")!.width).toBeGreaterThan(before + 20);
});
test("Resizable Vertical drags header boundary", async () => {
  const app = await page("resizable");
  const before = app.layout("id:header-pane")!.height;
  await app.drag("label:Resize header", { x: 0, y: 30 });
  expect(app.layout("id:header-pane")!.height).toBeGreaterThan(before + 15);
});
test("Resizable WithHandle drags sidebar boundary", async () => {
  const app = await page("resizable");
  const before = app.layout("id:sidebar-pane")!.width;
  await app.drag("label:Resize sidebar", { x: 40, y: 0 });
  expect(app.layout("id:sidebar-pane")!.width).toBeGreaterThan(before + 20);
});
test("Direction TabsKeyboard mirrors placement and moves focus in reading order", async () => {
  const app = await page("direction");
  expect(app.layout("id:rtl-chat")!.x).toBeGreaterThan(app.layout("id:rtl-runs")!.x);
  await app.press("role:button[Focus tabs]");
  await app.keyboard.press("left");
  expect(app.accessibility("id:rtl-runs")?.selected).toBe(true);
  expect(app.viewStyle("id:rtl-runs")?.opacity).toBe(0.75);
  await app.keyboard.press("right");
  expect(app.accessibility("id:rtl-chat")?.selected).toBe(true);
  await app.keyboard.press("end");
  expect(app.accessibility("role:tab[Tools]")?.selected).toBe(true);
  await app.keyboard.press("down");
  expect(app.accessibility("role:tab[Tools]")?.selected).toBe(true);
});
// On the Rust shell: agentui's part names (`agent-app-panel`,
// `agent-app-titlebar-panel`), its panel's names (Expand, Collapse; its edge named by its title),
// a row named by its text and mark, a project's button by its name, one child's "Hide the
// conversation under …".
test("AgentApp PanelReopensAtItsWidth retains resized width and draft", async () => {
  const app = await page("agent-app");
  await app.press("role:button[Toggle Sidebar] >> nth=0");
  await app.press("role:button[Preview]");
  const before = app.layout("id:agent-app-panel")!.width;
  await app.drag("role:adjustable[Preview]", { x: -32, y: 0 });
  const after = app.layout("id:agent-app-panel")!.width;
  expect(after).toBeGreaterThan(before + 20);
  await app.type("label:Panel draft", "draft survives");
  await app.press("role:button[Expand]");
  await app.press("role:button[Collapse]");
  expect(app.value("label:Panel draft")).toBe("draft survives");
  await app.press("id:agent-app-titlebar-panel >> role:button[Preview]");
  await app.press("role:button[Preview]");
  expect(Math.abs(app.layout("id:agent-app-panel")!.width - after)).toBeLessThan(2);
  expect(app.value("label:Panel draft")).toBe("draft survives");
});
test("Sidebar folds survive area unmounts", async () => {
  const app = await page("agent-app-sidebar");
  await app.press("role:button[Hide the conversation under Review the example]");
  await app.press("role:button[Files]");
  await app.press("role:button[Chat]");
  expect(app.count("role:button[Check the example Needs you]")).toBe(0);
  expect(app.count("role:button[Show the conversation under Review the example]")).toBe(1);
});
test("FoldProvider restores choices and reports persistence", async () => {
  const app = await page("fold");
  expect(app.count("text:Example content")).toBe(0);
  await app.press("text:Open example");
  expect(app.texts()).toContain('{"example":true}');
  await app.press("text:Close example");
  await app.press("text:Unmount example");
  await app.press("text:Mount example");
  expect(app.count("text:Example content")).toBe(0);
  await app.press("text:Reveal example");
  expect(app.count("text:Example content")).toBe(1);
});
test("Sidebar Menus invoke independent project and conversation actions", async () => {
  const app = await page("agent-app-sidebar");
  await app.hover("role:button[Review the example Running]");
  await app.press("role:button[More for Review the example]");
  await app.press("role:menuitem[Rename]");
  expect(app.texts()).toContain("Rename review");
  await app.hover("role:button[app] >> nth=0");
  await app.press("role:button[More for app] >> nth=0");
  await app.press("role:menuitem[Open project]");
  expect(app.texts()).toContain("Opened project app");
});
test("Sidebar native links report application destinations", async () => {
  const app = await page("agent-app-links");
  await app.press("role:link[app]");
  expect(app.texts()).toContain("#/projects/app");
  await app.press("role:link[Review example]");
  expect(app.texts()).toContain("#/conversations/review");
});
