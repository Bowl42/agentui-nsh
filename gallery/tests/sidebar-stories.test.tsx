// Ports source sidebar grouping, reader-arrival and secondary-click story interactions.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const headless = await isHeadless();
// On the Rust sidebar, agentui's: a place's heading is the button that folds it
// (no separate header), the hide button's words are agentui's, a project row is found by its
// button, and a row's actions are always there for a screen reader and the keys, shown (opaque)
// only for the row under the pointer or the keys on a desktop. Listed by project, a project of an
// unavailable place is a plain row (agentui marks only a project's own `unavailable`); a project
// row in a list says its status in its name.
const shown = (app: Awaited<ReturnType<typeof story>>, s: string) => app.viewStyle(s)?.effectiveOpacity ?? 0;
async function story(mode = "Tree") {
  const app = await open("fixtures/sidebar-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  if (mode !== "Tree") await app.press(`role:button[${mode}]`);
  return app;
}
test("Sidebar OneGroup hides grouping controls and place headers", async () => {
  const app = await story("One");
  expect(app.count("role:tablist[Group by]")).toBe(0);
  expect(app.count("text:Projects")).toBe(1);
  expect(app.count("role:button[app]")).toBe(1);
  expect(app.count("role:button[Local]")).toBe(0);
});
test("Sidebar Controlled reports grouping without changing the controlled value", async () => {
  const app = await story("Controlled");
  await app.press("role:tab[Projects]");
  expect(app.texts()).toContain("Group project");
  expect(app.accessibility("role:tab[Locations]")?.selected).toBe(true);
  expect(app.count("role:button[linux-box]")).toBe(1);
});
test("Sidebar GroupModeList routes project links before unassigned rows", async () => {
  const app = await story("List");
  const project = app.layout("role:link[docs Needs you]")!,
    loose = app.layout("role:button[Unassigned example]")!;
  expect(project.y).toBeLessThan(loose.y);
  expect(app.count("role:button[Local]")).toBe(1);
  expect(app.count("role:button[linux-box]")).toBe(1);
  await app.press("role:link[docs Needs you]");
  expect(app.texts()).toContain("#docs");
});
test("Sidebar OpensWhereTheReaderArrives respects deliberate folds until arrival", async () => {
  const app = await story();
  await app.press("role:button[app]");
  await app.wait(50);
  expect(app.accessibility("role:button[app]")?.expanded).toBe(false);
  await app.press("role:button[To docs]");
  expect(app.accessibility("role:button[app]")?.expanded).toBe(false);
  await app.press("role:button[To cache]");
  expect(app.accessibility("role:button[app]")?.expanded).toBe(true);
  await app.press("role:button[app]");
  await app.press("role:button[app]");
  await app.press("role:button[To docs]");
  expect(app.accessibility("role:button[app]")?.expanded).toBe(true);
});
test("Sidebar ChildrenCountForTheirProject reopens every ancestor of a grandchild", async () => {
  const app = await story();
  await app.press("role:button[docs]");
  expect(app.count("role:image[Needs you]")).toBe(1);
  expect(app.count("role:button[docs Needs you]")).toBe(1);
  await app.press("role:button[Hide the conversation under Check example]");
  await app.press("role:button[Hide 2 conversations under Review example]");
  await app.press("role:button[app]");
  await app.press("role:button[To spec]");
  expect(app.accessibility("role:button[app]")?.expanded).toBe(true);
  expect(app.count("role:button[Read example spec]")).toBe(1);
});
test("Sidebar secondary-click menus dismiss without changing selection", async () => {
  const app = await story();
  await app.rightClick("role:button[Check cache]");
  expect(app.count("role:menuitem[Delete]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:menuitem[Delete]")).toBe(0);
  await app.rightClick("role:button[app]");
  expect(app.count("role:menuitem[Open project]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:menuitem[Open project]")).toBe(0);
  expect(app.texts()).toContain("Ready");
});

test("Sidebar GroupMode suppresses offline creation and aligns group actions", async () => {
  const app = await story();
  expect(app.count("role:button[Offline place · Offline]")).toBe(1);
  expect(app.count("role:button[New conversation in archive]")).toBe(0);
  expect(app.count("role:button[Add project in Offline place]")).toBe(0);
  await app.hover("role:button[app]");
  expect(app.count("role:button[New conversation in app]")).toBe(1);
  await app.hover("role:button[docs]");
  expect(app.count("role:button[New conversation in docs]")).toBe(1);
  expect(app.texts()).toContain("Nothing here yet");
  const add = app.layout("role:button[Add project in linux-box]")!;
  const label = app.layout("role:button[linux-box]")!;
  expect(Math.abs(add.y + add.height / 2 - label.y - label.height / 2)).toBeLessThanOrEqual(0.5);
  expect(app.layout("role:button[docs]")!.y).toBeLessThan(app.layout("role:button[Unassigned example]")!.y);
  await app.press("role:button[linux-box]");
  expect(app.accessibility("role:button[linux-box]")?.expanded).toBe(false);
  expect(app.count("role:button[Unassigned example]")).toBe(0);
  await app.press("role:button[linux-box]");
  expect(app.count("role:button[Unassigned example]")).toBe(1);
  await app.press("role:button[Add project in linux-box]");
  expect(app.texts()).toContain("Add remote");
});
test("Sidebar ProjectMode lists projects and returns from locations by keyboard", async () => {
  const app = await story();
  await app.press("role:tab[Projects]");
  for (const name of ["app", "docs", "archive"]) expect(app.count(`role:button[${name}]`)).toBe(1);
  expect(app.accessibility("role:tab[Projects]")?.selected).toBe(true);
  await app.press("role:tab[Locations]");
  expect(app.texts()).toContain("Group group");
  expect(app.count("role:button[linux-box]")).toBe(1);
  // Pointer activation does not take keyboard focus on the native host.
  // Four fixture controls, agentui's skip link, New conversation, then the active grouping tab.
  for (let i = 0; i < 7; i++) await app.keyboard.press("tab");
  await app.keyboard.press("left");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:tab[Projects]")?.selected).toBe(true);
  expect(app.count("role:button[linux-box]")).toBe(0);
});

test("Sidebar ProjectsAsGroups separates projects by 16pt and uses quiet group titles", async () => {
  const app = await story();
  await app.press("role:tab[Projects]");
  // The first project's last row, then 16pt, then the next project.
  const first = app.layout("role:button[Check cache]")!,
    second = app.layout("role:button[docs]")!;
  expect(second.y - first.y - first.height).toBe(16);
  if (headless) {
    const project = app.spanStyle("role:button[docs] >> text:docs"),
      row = app.spanStyle("text:Read notes");
    expect(project.fontSize).toBe(13);
    expect(project.fontWeight).toBe(500);
    expect(row.fontSize).toBe(14);
    expect(project.color).not.toBe(row.color);
  }
});

test("Sidebar project actions appear only for the hovered project and remain open with its menu", async () => {
  const app = await story();
  expect(shown(app, "role:button[More for app]")).toBe(0);
  expect(shown(app, "role:button[New conversation in app]")).toBe(0);
  await app.hover("role:button[app]");
  expect(shown(app, "role:button[More for app]")).toBe(1);
  expect(shown(app, "role:button[New conversation in app]")).toBe(1);
  expect(shown(app, "role:button[More for docs]")).toBe(0);
  await app.press("role:button[More for app]");
  expect(app.count("role:menuitem[Open project]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(250);
  await app.press("role:button[To docs]");
  await app.hover("role:button[docs]");
  expect(shown(app, "role:button[More for app]")).toBe(0);
  expect(shown(app, "role:button[More for docs]")).toBe(1);
});
