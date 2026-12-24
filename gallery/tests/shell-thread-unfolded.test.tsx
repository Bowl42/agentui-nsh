// Source Unfolded keeps the integrated thread beside its rail while the sidebar overlays it.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-rail`, `-header`, `-sidebar`) where the TSX
// library had its own; agentui places `RailControls` in `agent-app-rail` before `<nav aria-label="Areas">`.
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("Screens Unfolded preserves the thread column while navigation opens beside its rail", async () => {
  const app = await open("fixtures/shell-thread-unfolded.tsx", {
    platform: "ios",
    width: 690,
    height: 880,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  const rail = app.layout("id:agent-app-rail")!;
  const main = app.layout("role:group[Main]")!;
  expect(main.x).toBe(rail.x + rail.width);
  expect(main.width).toBe(634);
  await app.press("id:agent-app-rail >> role:button[Toggle Sidebar]");
  expect(app.layout("role:navigation[Projects and conversations]")!.x).toBeGreaterThanOrEqual(rail.x + rail.width);
  expect(app.layout("role:group[Main]")!.width).toBe(634);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
});
phoneTest("Screens TabletUpright retains navigation and a main column at least 432 points wide", async () => {
  const app = await open("fixtures/shell-thread-unfolded.tsx", {
    platform: "ios",
    width: 768,
    height: 1024,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  const rail = app.layout("id:agent-app-rail")!;
  const main = app.layout("role:group[Main]")!;
  const side = app.layout("id:agent-app-sidebar")!;
  expect(app.count("role:navigation[Areas] >> role:button[Projects]")).toBe(1);
  expect(app.count("role:navigation[Projects and conversations] >> role:button[Projects]")).toBe(0);
  expect(main.width).toBeGreaterThanOrEqual(432);
  expect(side.width).toBeGreaterThanOrEqual(208);
  expect(side.x).toBeGreaterThanOrEqual(rail.x + rail.width);
  expect(main.x).toBeGreaterThanOrEqual(side.x + side.width);
  expect(main.y).toBe(8);
});
phoneTest("Screens PhoneSidebar uses an eighty percent sheet and readable selected navigation", async () => {
  const app = await open("fixtures/shell-thread-unfolded.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("id:agent-app-header >> role:button[Toggle Sidebar]");
  const navigation = app.layout("role:navigation[Projects and conversations]")!;
  expect(navigation.x).toBe(0);
  // agentui's SheetContent (`w-4/5 border-r`): 312pt sheet with a 1pt trailing border (311pt inner nav).
  expect(navigation.width).toBe(311);
  expect(app.layout("role:button[app]")!.height).toBe(44);
  expect(app.spanStyle("role:button[app] >> text:app")!.fontSize).toBe(16);
  expect(app.count("role:button[app] >> text:12")).toBe(1);
  expect(app.accessibility("role:button[Review app]")?.selected).toBe(true);
});

phoneTest("Screens Tablet keeps the 268 point sidebar controls beside its area-only rail", async () => {
  const app = await open("fixtures/shell-thread-unfolded.tsx", {
    platform: "ios",
    width: 1024,
    height: 640,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  expect(app.layout("id:agent-app-sidebar")!.width).toBe(268);
  expect(app.layout("id:agent-app-rail")!.width).toBe(48);
  expect(app.count("id:agent-app-rail >> role:button[Toggle Sidebar]")).toBe(0);
  expect(app.count("role:navigation[Projects and conversations] >> role:button[New conversation]")).toBe(1);
  expect(app.count("role:navigation[Projects and conversations] >> role:button[Search]")).toBe(1);
  expect(app.count("id:agent-app-header >> role:button[Toggle Sidebar]")).toBe(1);
  expect(app.count("id:agent-app-header >> text:Review app")).toBe(1);
  expect(app.spanStyle("text:Check the example configuration.")!.fontSize).toBe(16);
});
phoneTest("Screens TabletFolded retains the rail actions beside a readable conversation", async () => {
  const app = await open("fixtures/shell-thread-tablet-folded.tsx", {
    platform: "ios",
    width: 768,
    height: 1024,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  const main = app.layout("role:group[Main]")!;
  const rail = app.layout("id:agent-app-rail")!;
  const first = app.layout("id:agent-app-rail >> role:button[Toggle Sidebar]")!;
  const search = app.layout("id:agent-app-rail >> role:button[Search]")!;
  const area = app.layout("role:navigation[Areas] >> role:button[Projects]")!;
  const header = app.layout("id:agent-app-header")!;
  expect(main.x).toBe(rail.x + rail.width);
  expect(main.y).toBe(8);
  expect(rail.width).toBe(48);
  expect(first.y + first.height / 2).toBe(header.y + header.height / 2);
  expect(area.y - search.y - search.height).toBe(13);
  expect(area.width).toBeGreaterThanOrEqual(44);
  expect(app.count("id:agent-app-rail >> role:button[New conversation]")).toBe(1);
  expect(app.spanStyle("text:Check the example configuration.")!.fontSize).toBe(16);
});
