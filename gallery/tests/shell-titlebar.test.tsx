// Source titlebar plays assert placement, link behavior and native system insets.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-titlebar`, `-header`,
// `-titlebar-start`), the sidebar by its landmark, and the card under the bar its main area.
async function shell() {
  return open("./fixtures/shell-titlebar.tsx", { platform: "macos", width: 1000, height: 800 });
}
test("HeaderTitleNode follows its nested Models link once from the titlebar", async () => {
  const app = await shell();
  expect(app.count("id:agent-app-titlebar >> role:header >> role:link[Models]")).toBe(1);
  expect(app.count("role:group[Main] >> id:agent-app-header")).toBe(0);
  await app.press("role:link[Models]");
  expect(app.texts()).toContain("Back: 0 · Followed: 1");
});
test("NoTitlebar keeps exactly one header in main across presentation changes", async () => {
  const app = await shell();
  await app.press("text:No titlebar");
  expect(app.count("id:agent-app-titlebar")).toBe(0);
  expect(app.count("role:group[Main] >> id:agent-app-header")).toBe(1);
  await app.press("role:link[Models]");
  expect(app.texts()).toContain("Back: 0 · Followed: 1");
  await app.press("text:Titlebar");
  expect(app.count("id:agent-app-header")).toBe(1);
  expect(app.count("id:agent-app-titlebar >> id:agent-app-header")).toBe(1);
  await app.press("role:link[Models]");
  expect(app.texts()).toContain("Back: 0 · Followed: 2");
});
test("TitlebarSystemRow centers controls under its top inset and clears status items", async () => {
  const app = await shell();
  await app.press("text:System row");
  const bar = app.layout("id:agent-app-titlebar")!;
  const back = app.layout("role:button[Back]")!;
  expect(bar.height).toBe(52);
  expect(Math.abs(back.y + back.height / 2 - (bar.y + 8 + 44 / 2))).toBeLessThan(1);
  expect(app.layout("id:agent-app-header")!.x + app.layout("id:agent-app-header")!.width).toBeLessThan(873);
});
test("TitlebarInset places main below the 52 point native system row", async () => {
  const app = await shell();
  await app.press("text:Inset");
  const bar = app.layout("id:agent-app-titlebar")!;
  expect(bar.height).toBe(52);
  expect(app.layout("role:button[Back]")!.x).toBeGreaterThan(79);
  expect(app.layout("role:group[Main]")!.y).toBe(bar.y + 52);
  await app.press("role:button[Back]");
  expect(app.texts()).toContain("Back: 1 · Followed: 0");
});
test("Titlebar aligns its start divider with the sidebar and retains control order when closed", async () => {
  const app = await shell();
  // The divider at the start's end runs on down as the line between the sidebar and the main
  // area: the sidebar's box includes that line, the navigation inside it does not.
  const main = app.layout("role:group[Main]")!;
  const start = app.layout("id:agent-app-titlebar-start")!;
  expect(Math.abs(start.x + start.width - main.x)).toBeLessThan(1);
  const back = app.layout("role:button[Back]")!;
  const forward = app.layout("role:button[Forward]")!;
  const toggle = app.layout("role:button[Toggle Sidebar]")!;
  expect(back.x).toBeLessThan(forward.x);
  expect(forward.x).toBeLessThan(toggle.x);
  expect(app.accessibility("role:button[Forward]")?.disabled).toBe(true);
  const titleBefore = app.layout("role:link[Models]")!.x;
  await app.press("role:button[Toggle Sidebar]");
  expect(app.layout("role:button[Toggle Sidebar]")!.x).toBe(toggle.x);
  expect(app.layout("role:link[Models]")!.x).toBeLessThan(titleBefore);
  expect(app.layout("role:link[Models]")!.x).toBeGreaterThan(toggle.x + toggle.width);
});

test("WindowControlsOverlay clears the native system controls without a supplied inset", async () => {
  const app = await shell();
  const inset = Number(app.accessibility("id:native-inset")!.name);
  expect(Number.isFinite(inset)).toBe(true);
  expect(app.layout("role:button[Back]")!.x >= inset).toBe(true);
  const bar = app.layout("id:agent-app-titlebar")!;
  expect(app.layout("role:group[Main]")!.y).toBe(bar.y + bar.height);
});

test("Titlebar keeps one clipped card below its divider with navigation open and closed", async () => {
  const app = await shell();
  const bar = app.layout("id:agent-app-titlebar")!;
  const frame = app.viewStyle("id:agent-app-titlebar")!.backgroundColor;
  const navigation = app.viewStyle("role:navigation[Projects and conversations]")!.backgroundColor;
  // agentui: one card of the sidebar and the main area, both on the page's colour, on the window's frame.
  expect(frame === navigation).toBe(false);
  expect(navigation).toBe(app.viewStyle("role:group[Main]")!.backgroundColor);
  expect(app.layout("id:agent-app-main")!.y).toBe(bar.y + bar.height);
  expect(app.layout("role:group[Main]")!.y).toBe(bar.y + bar.height);
  await app.press("role:button[Toggle Sidebar]");
  expect(app.layout("id:agent-app-main")!.y).toBe(bar.y + bar.height);
  expect(app.layout("role:group[Main]")!.x).toBe(0);
});
