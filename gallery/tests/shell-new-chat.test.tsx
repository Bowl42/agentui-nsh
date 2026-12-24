// NewChat and PhoneNewChat source plays: context dividers and a real composer inside the starting dock.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids. A context pill is
// agentui's 36pt under a finger (`pointer-coarse:h-9`; its 44pt is a hit area, not its box); an
// option is named by its name then its path.
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
test("Screens NewChat centers short dividers between quiet context pills and selects a project", async () => {
  const app = await open("fixtures/shell-new-chat.tsx", { platform: "macos", width: 1100, height: 800 });
  const pill = app.layout("role:button[Runs on Local]")!;
  for (const id of [0, 1]) {
    const line = app.layout(`id:composer-context-line:${id}`)!;
    expect(line.height).toBe(16);
    expect(Math.abs(line.y + line.height / 2 - pill.y - pill.height / 2)).toBeLessThan(1);
  }
  expect(pill.height).toBe(28);
  expect(app.count("id:composer:frame >> id:composer-context")).toBe(1);
  await app.press("role:button[Project: app]");
  await app.press("role:option[docs ~/code/docs]");
  expect(app.count("role:button[Project: docs]")).toBe(1);
  await app.type("id:composer:editor", "Review the example");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Review the example");
});
phoneTest("Screens PhoneNewChat keeps the real editor in a dock flush with the starting screen foot", async () => {
  const app = await open("fixtures/shell-new-chat-phone.tsx", { platform: "ios", width: 390, height: 844 });
  const start = app.layout("id:agent-app-start")!,
    dock = app.layout("id:agent-app-dock")!;
  expect(Math.abs(start.y + start.height - dock.y - dock.height)).toBeLessThan(1);
  expect(app.count("id:agent-app-start >> id:agent-app-dock >> id:composer:editor")).toBe(1);
  expect(app.layout("role:button[Runs on Local]")!.height).toBe(36);
});
