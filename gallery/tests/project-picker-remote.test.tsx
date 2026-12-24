// Remote story checks pagination, server filtering and search handoff to Add project.
import { test, open, expect } from "nsh/test";
// On the Rust picker: an option is named by its text, its name then its path
// (agentui's DOM), without the TSX library's " · ".
test("Remote picker loads a page at the end and keeps caller-filtered results and the selected name", async () => {
  const app = await open("fixtures/project-picker-remote.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.press("id:remote-project");
  await app.waitFor("label:Search projects");
  expect(app.texts()).toContain("Rows: 20");
  expect(app.texts()).toContain("Loads: 0");
  await app.scroll("role:listbox", 600);
  await app.waitUntil(() => app.texts().includes("Rows: 40") && app.texts().includes("Request settled"));
  expect(app.texts()).toContain("Rows: 40");
  expect(app.texts()).toContain("Loads: 1");
  await app.press("role:option[project-12 ~/code/project-12]");
  await app.waitUntil(() => app.accessibility("id:remote-project")?.name === "Project: project-12");
  expect(app.accessibility("id:remote-project")?.name).toBe("Project: project-12");
  await app.waitUntil(() => app.count("role:listbox") === 0);
  await app.waitUntil(() => app.texts().includes("Rows: 20") && app.texts().includes("Request settled"));
  await app.press("id:remote-project");
  await app.waitFor("label:Search projects");
  await app.type("label:Search projects", "project-4");
  await app.waitUntil(() => app.texts().includes("Rows: 7") && app.texts().includes("Request settled"));
  expect(app.texts()).toContain("Rows: 7");
  expect(app.count("text:No projects found")).toBe(0);
  expect(app.count("role:option[No project]")).toBe(0);
  expect(app.count("role:option[project-47 ~/code/project-47]")).toBe(1);
  expect(app.count("role:option[project-12 ~/code/project-12]")).toBe(1);
  await app.type("label:Search projects", "x");
  await app.waitFor("text:No projects found");
  expect(app.texts()).toContain("No projects found");
  await app.press("role:button[Add project…]");
  expect(app.texts()).toContain("Add:project-4x");
  expect(app.accessibility("id:remote-project")?.name).toBe("Project: project-12");
});
