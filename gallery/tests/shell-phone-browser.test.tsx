// Source phone Browser pane expands to the window and returns to a 48pt inset.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-panel-row`) and default labels (`Expand`,
// `Collapse`, `Close`; in a host system row, agentui's `AgentAppPanelClose` becomes the panel
// trigger named by its title, `Preview`).
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("PhoneBrowserPanel expands its own bar and keeps one close action", async () => {
  const app = await open("fixtures/shell-phone-browser.tsx", { platform: "ios", width: 390, height: 844 });
  const bar = () => app.layout("role:dialog[Preview] >> id:browser-bar")!;
  expect(bar().y - 48).toBeLessThanOrEqual(24);
  expect(bar().y).toBeGreaterThanOrEqual(48);
  expect(app.count("role:button[Close]")).toBe(1);
  await app.press("role:button[Expand]");
  expect(bar().y).toBe(0);
  expect(bar().width).toBe(390);
  expect(app.count("label:Resize sheet")).toBe(0);
  await app.press("role:button[Collapse]");
  expect(bar().y).toBeGreaterThanOrEqual(48);
  await app.press("role:button[Close]");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
});
phoneTest("TabletPanelExpandSystemRow keeps browser buttons clear of host status items", async () => {
  const app = await open("fixtures/shell-browser-system-row.tsx", {
    platform: "ios",
    width: 768,
    height: 1024,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
  });
  await app.press("role:button[Expand]");
  const row = app.layout("id:agent-app-panel-row")!;
  expect(row.y).toBe(8);
  expect(row.height).toBe(44);
  expect(app.count("id:agent-app-panel-row >> id:browser-bar")).toBe(1);
  for (const name of ["Collapse", "Preview"]) {
    const box = app.layout(`role:button[${name}]`)!;
    expect(box.x + box.width).toBeLessThanOrEqual(648);
  }
  await app.press("role:button[Collapse]");
  expect(app.count("id:agent-app-panel-row")).toBe(0);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("role:dialog")).toBe(0);
});
