// AgentUsing: an exact-size interception layer, target/cursor, and reader takeover.
import { test, open, expect } from "nsh/test";
test("BrowserWeb AgentUsing: target and cursor cover the page until reader takeover", async () => {
  using app = await open("./fixtures/browser-agent.tsx", { width: 560, height: 700, platform: "macos" });
  expect(app.texts()).toContain("Agent is using the browser · Clicking Get started");
  expect(app.texts()).toContain("Click");
  const layer = app.layout("id:browser-agent-layer")!,
    stage = app.layout("id:browser-web-stage")!,
    target = app.layout("id:browser-agent-target")!,
    cursor = app.layout("id:browser-agent-cursor")!;
  expect(layer.width).toBe(stage.width);
  expect(layer.height).toBe(stage.height);
  // agentui's BoxOutline sits 4pt outside the box (x - 4, y - 4, width + 8, height + 8);
  // the old TSX library drew the target flush with the box.
  expect(target.x - layer.x).toBe(28);
  expect(target.y - layer.y).toBe(220);
  expect(target.width).toBe(102);
  expect(target.height).toBe(40);
  expect(cursor.x - layer.x).toBe(108);
  expect(cursor.y - layer.y).toBe(266);
  await app.press("id:browser-agent-layer");
  expect(app.texts()).toContain("Takeovers: 0");
  await app.press("role:button[Take over]");
  expect(app.texts()).toContain("Takeovers: 1");
  expect(app.count("id:browser-agent-layer")).toBe(0);
});
