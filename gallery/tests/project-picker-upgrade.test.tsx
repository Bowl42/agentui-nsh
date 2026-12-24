// v0.1.55 source plays: caller opening, trailing details and required project choices.
import { test, open, expect } from "nsh/test";
// On the Rust picker: the tick's test id is `project-tick:<id>`.
async function fixture() {
  return open("fixtures/project-picker-upgrade.tsx", { platform: "macos", width: 1000, height: 800 });
}
test("ProjectPicker Controlled opens from the app, searches, selects and closes with Escape", async () => {
  const app = await fixture();
  await app.press("role:button[Open from the app]");
  await app.waitFor("label:Search projects");
  for (const key of "docs") await app.keyboard.press(key);
  expect(app.value("label:Search projects")).toBe("docs");
  await app.press("role:option");
  await app.waitFor("text:Picker closed");
  expect(app.accessibility("id:controlled-project")?.name).toBe("Project: docs");
  await app.press("id:controlled-project");
  await app.waitFor("text:Picker open");
  await app.keyboard.press("escape");
  await app.waitFor("text:Picker closed");
});
test("ProjectPicker Details announces the path before trailing bounded detail", async () => {
  const app = await fixture();
  await app.press("id:controlled-project");
  await app.press("role:option[app ~/code/app main · 2h]");
  await app.press("id:controlled-project");
  expect(app.accessibility("role:option[app ~/code/app main · 2h]")?.checked).toBe("true");
  const row = app.layout("role:option[app ~/code/app main · 2h]")!;
  const detail = app.layout("id:project-detail:app")!;
  expect(detail.x).toBeGreaterThan(row.x + row.width / 2);
  const tick = app.layout("id:project-tick:app")!;
  expect(detail.x + detail.width).toBeLessThan(tick.x);
  const long = app.layout("id:project-detail:docs")!;
  expect(long.width).toBeLessThan(row.width * 0.4);
  expect(long.height).toBeLessThan(24);
  // An element detail (a branch icon beside its name) sits in the same place and is read by its label.
  const site = app.layout("role:option[site ~/code/acme/packages/web/apps/marketing/site fix/header · 5m]")!;
  const branch = app.layout("id:project-detail:site")!;
  expect(branch.x).toBeGreaterThan(site.x + site.width / 2);
  expect(branch.width).toBeLessThan(site.width * 0.4);
  expect(app.count("text:fix/header")).toBe(1);
  // The view takes the slot's width: its time stays whole inside it while the branch shrinks.
  const time = app.layout("text:5m")!;
  expect(time.x + time.width).toBeLessThanOrEqual(branch.x + branch.width);
  expect(time.clipped).toBe(false);
  // A long path stays on one line, as agentui's truncate, and leaves the branch room.
  const path = app.layout("text:~/code/acme/packages/web/apps/marketing/site")!;
  expect(path.height).toBeLessThanOrEqual(16);
  expect(app.layout("text:fix/header")!.width).toBeGreaterThan(20);
});
test("ProjectPicker NoNone keeps the placeholder but offers only projects", async () => {
  const app = await fixture();
  expect(app.accessibility("id:no-none-project")?.name).toBe("Project: Choose a project");
  await app.press("id:no-none-project");
  expect(app.count("role:option")).toBe(3);
  expect(app.count("role:option[Choose a project]")).toBe(0);
  await app.press("role:option[docs ~/code/docs A long project detail that must stay within its row]");
  expect(app.accessibility("id:no-none-project")?.name).toBe("Project: docs");
});
test("ProjectPicker NoNoneGroups removes none from every place", async () => {
  const app = await fixture();
  await app.press("id:no-none-groups");
  expect(app.count("role:option")).toBe(3);
  expect(app.count("text:No project on Local")).toBe(0);
  expect(app.count("text:No project on linux-box")).toBe(0);
});
