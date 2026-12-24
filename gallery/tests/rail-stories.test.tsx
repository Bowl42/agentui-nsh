// Rail source plays, with modifier routing kept as a named native API gap.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids. The rail's areas
// are agentui's `<nav>` inside its column (`agent-app-rail`), whose padding is the footer's inset.
const shell = () => open("./fixtures/rail-stories.tsx", { platform: "macos", width: 1000, height: 800 });
test("Rail Routes follows native links and keeps Search an action", async () => {
  const app = await shell();
  await app.press("role:link[Files]");
  expect(app.texts()).toContain("Route: /files · Searches: 0");
  expect(app.count("role:button[All files]")).toBe(1);
  await app.press("role:button[Search]");
  expect(app.texts()).toContain("Route: /files · Searches: 1");
});
test("Rail Toggle changes pressed state without claiming the selected area", async () => {
  const app = await shell();
  expect(String(app.accessibility("role:button[Dark theme]")?.pressed)).toBe("false");
  await app.press("role:button[Dark theme]");
  expect(String(app.accessibility("role:button[Dark theme]")?.pressed)).toBe("true");
  expect(app.accessibility("role:button[Dark theme]")?.selected).toBe(false);
  await app.press("role:link[Files]");
  expect(String(app.accessibility("role:button[Dark theme]")?.pressed)).toBe("true");
});
test("Rail Brand tiles letters while the custom logo fills its own mark", async () => {
  const app = await shell();
  expect(app.viewStyle("role:image[Letters]")?.backgroundColor).toBeTruthy();
  expect(app.viewStyle("role:image[Logo]")?.backgroundColor ?? "transparent").toBe("transparent");
  expect(app.layout("role:image[Logo]")!.width).toBe(24);
});
test("Rail Default aligns the inset bar and footer and remains after sidebar collapse", async () => {
  const app = await shell();
  const rail = app.layout("id:agent-app-rail")!;
  const chat = app.layout("role:link[Chat]")!;
  const bar = app.layout("id:agent-app-sidebar-bar")!;
  const settings = app.layout("role:link[Settings]")!;
  expect(chat.y + chat.height / 2).toBe(bar.y + bar.height / 2);
  const column = rail;
  expect(column.y + column.height - settings.y - settings.height).toBe(16);
  expect(app.layout("id:agent-app-sidebar-bar")!.x).toBe(rail.x + rail.width + 8);
  await app.hover("role:link[Chat]");
  expect(app.texts()).toContain("Chat");
  await app.keyboard.press("ctrl+b");
  // Closed, the main area takes the sidebar's room (agentui's offcanvas keeps the sidebar in the
  // page, off screen).
  expect(app.layout("role:group[Main]")!.x).toBe(rail.x + rail.width);
  expect(app.layout("id:agent-app-rail")!.width).toBe(48);
  expect(app.layout("role:group[Main]")!.x).toBeGreaterThanOrEqual(rail.x + rail.width);
  await app.keyboard.press("ctrl+b");
  expect(app.layout("role:group[Main]")!.x).toBeGreaterThan(rail.x + rail.width + 200);
});
test("Rail PlainSidebar keeps its first area level with the plain topbar", async () => {
  const app = await shell();
  await app.press("role:button[Toggle plain sidebar]");
  const rail = app.layout("id:agent-app-rail")!;
  const chat = app.layout("role:link[Chat]")!;
  const bar = app.layout("id:agent-app-sidebar-bar")!;
  expect(chat.y + chat.height / 2).toBe(bar.y + bar.height / 2);
  // A plain sidebar is no card: its bar starts at its edge, by the rail (agentui's).
  expect(bar.x).toBe(rail.x + rail.width);
  expect(chat.y + chat.height / 2 - app.layout("id:agent-app-rail")!.y).toBe(24);
});
test("Level shares the rail sidebar and main header center and footer inset", async () => {
  const app = await shell();
  const rail = app.layout("role:link[Chat]")!,
    side = app.layout("id:agent-app-sidebar-bar")!,
    header = app.layout("id:agent-app-header")!;
  const center = (r: { y: number; height: number }) => r.y + r.height / 2;
  expect(center(rail)).toBe(32);
  expect(center(side)).toBe(center(rail));
  expect(center(header)).toBe(center(rail));
  expect(center(app.layout("role:link[Settings]")!)).toBe(center(app.layout("role:button[Account]")!));
});
