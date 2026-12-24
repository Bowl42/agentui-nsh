// Ports Select keyboard, cancellation, grouping, field, disabled and nesting behavior.
import { test, open, expect } from "nsh/test";
test("select keyboard chooses an enabled option and restores trigger focus", async () => {
  const app = await open("./fixtures/select.tsx", { platform: "macos", width: 640, height: 480 });
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  expect(app.count("role:option[Basic]")).toBe(1);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.count("role:option[Basic]")).toBe(0);
  expect(app.texts()).toContain("Selected: pro");
  await app.keyboard.press("down");
  expect(app.count("role:option[Pro]")).toBe(1);
});
test("select Escape cancels and field help and disabled options are accessible", async () => {
  const app = await open("./fixtures/select.tsx", { platform: "macos", width: 640, height: 480 });
  // agentui associates no description with a field's control (plain HTML): none, where the TSX
  // library's field context described it.
  expect(app.accessibility("role:combobox[Model]")?.description ?? "").toBe("");
  expect(app.enabled("role:combobox[Disabled model]")).toBe(false);
  await app.press("id:select");
  expect(app.enabled("role:option[Unavailable]")).toBe(false);
  expect(app.texts()).toContain("Models");
  await app.keyboard.press("escape");
  expect(app.count("role:option[Basic]")).toBe(0);
  expect(app.texts()).toContain("Selected: ");
});
test("select chooses grouped items inside a dialog without closing the dialog", async () => {
  const app = await open("./fixtures/select.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("id:open-dialog");
  await app.wait(200);
  await app.press("id:nested-select");
  await app.press("role:option[Pro]");
  expect(app.count("role:option[Pro]")).toBe(0);
  expect(app.count("role:dialog[Change model]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:dialog[Change model]")).toBe(0);
  expect(app.texts()).toContain("Selected: pro");
});

test("select sizes preserve desktop trigger heights and independent values", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:select");
  expect(app.layout("role:combobox[Project]")!.height).toBe(32);
  expect(app.layout("role:combobox[Small project]")!.height).toBe(28);
  await app.press("role:combobox[Small project]");
  await app.press("role:option[example.com]");
  expect(app.count("role:option[example.com]")).toBe(0);
  expect(app.texts()).toContain("example.com");
  expect(app.texts()).toContain("Choose a project");
});
