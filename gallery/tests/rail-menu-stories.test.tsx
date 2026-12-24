// Ports area menu labels, current selection and stable narrow compaction from the shell stories.
import { test, open, expect } from "nsh/test";
const areas = "role:navigation[Areas]";
test("RailInSidebar shows named areas in one footer row and selects the current page", async () => {
  const app = await open("fixtures/rail-menu-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  expect(app.count(`${areas} >> text:Settings`)).toBe(1);
  expect(app.accessibility(`${areas} >> role:button[Chat]`)?.selected).toBe(true);
  const first = app.layout(`${areas} >> role:button[Chat]`)!;
  for (const label of ["Files", "Search", "Settings"])
    expect(app.layout(`${areas} >> role:button[${label}]`)!.y).toBe(first.y);
  expect(app.layout(areas)!.x).toBeGreaterThanOrEqual(0);
  expect(app.layout(areas)!.x).toBeLessThan(24);
  await app.press(`${areas} >> role:button[Settings]`);
  expect(app.count("role:header[Settings]")).toBe(1);
});
test("RailInSidebarNarrow keeps accessible names and stable icon-only layout after shrinking", async () => {
  const app = await open("fixtures/rail-menu-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.drag("label:Sidebar width", { x: -100, y: 0 });
  expect(app.count(`${areas} >> text:Settings`)).toBe(0);
  expect(app.count(`${areas} >> role:button[Settings]`)).toBe(1);
  const size = app.layout(areas)!;
  await app.wait(500);
  expect(app.layout(areas)!.height).toBe(size.height);
  expect(app.count(`${areas} >> text:Settings`)).toBe(0);
  await app.drag("label:Sidebar width", { x: 100, y: 0 });
  expect(app.count(`${areas} >> text:Settings`)).toBe(1);
});
test("UnfoldedRailInSidebar keeps the full-width main card and opens areas at the sheet foot", async () => {
  const app = await open("fixtures/rail-menu-unfolded.tsx", { platform: "macos", width: 690, height: 880 });
  const main = app.layout("role:group[Main]")!;
  expect(main.x).toBe(8);
  expect(main.width).toBe(674);
  expect(app.count(areas)).toBe(0);
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count(areas)).toBe(1);
  expect(app.layout("role:dialog")!.x).toBe(0);
  expect(app.layout(areas)!.y).toBeGreaterThan(700);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
  expect(app.layout("role:group[Main]")!.width).toBe(674);
});
