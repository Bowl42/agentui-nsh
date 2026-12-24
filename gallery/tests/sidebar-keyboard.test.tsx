// Source sidebar keyboard plays; macOS tooltips remain pointer-driven by the native host.
import { test, open, expect } from "nsh/test";
test("Sidebar Default opens workspace by keyboard and tabs through search and rows", async () => {
  const app = await open("fixtures/sidebar-keyboard.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.count("role:menuitem[Example]")).toBe(1);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Workspace: Example");
  await app.wait(250);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: Agents");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.count("id:sidebar")).toBe(0);
  await app.keyboard.press("ctrl+b");
  expect(app.count("id:sidebar")).toBe(1);
});
test("Sidebar CollapsibleIcon tabs to Agents and keeps its name for hover", async () => {
  const app = await open("fixtures/sidebar-icon-keyboard.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  // On macOS nsh tooltips are pointer-driven (Tab shows focus ring, hover shows the tooltip;
  // agentui uses standard Tooltip without the old TSX library's forced focus-open workaround).
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: Agents");
  await app.hover("role:button[Agents]");
  await app.wait(600);
  expect(app.texts()).toContain("Agents");
  await app.press("id:icon-toggle");
  expect(app.count("text:Chats")).toBe(1);
});
