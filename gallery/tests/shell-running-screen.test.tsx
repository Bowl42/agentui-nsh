// Source Running and PhoneRunning assertions cover typography, command surface and unclipped request edges.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
import { isHeadless } from "./target";
const headless = await isHeadless(),
  phoneTest = headless ? test : test.skip;
test("Screens Running aligns request and warning text around a 46 point command well", async () => {
  const app = await open("fixtures/shell-running-screen.tsx", { platform: "macos", width: 1280, height: 900 });
  const description = "text:The example command checks the local sample.";
  for (const text of [
    description,
    "text:Two example files were skipped.",
    "text:Review the sample configuration before continuing.",
  ]) {
    if (headless) expect(app.spanStyle(text).fontSize).toBe(13);
  }
  // agentui's CodeBlock without a header: its line, 12pt over and under it, and its border.
  expect(app.layout("id:screen-command")!.height).toBe(20 + 12 + 12 + 2);
  expect(app.viewStyle("id:screen-command")!.backgroundColor).toBe(
    app.viewStyle("id:screen-sidebar-color")!.backgroundColor,
  );
  expect(
    Math.abs(app.layout(description)!.x - app.layout("text:Two example files were skipped.")!.x),
  ).toBeLessThanOrEqual(1);
  await app.press("role:button[Allow once]");
  expect(app.texts()).toContain("Allowed example command");
});
phoneTest("Screens PhoneRunning leaves room around the request edge inside the work clip", async () => {
  const app = await open("fixtures/shell-running-phone.tsx", { platform: "ios", width: 390, height: 844 });
  const clip = app.layout("id:screen-work-clip")!,
    card = app.layout("id:screen-request")!;
  expect(clip.y + clip.height - card.y - card.height).toBeGreaterThanOrEqual(6);
  expect(card.x - clip.x).toBeGreaterThanOrEqual(6);
  expect(app.count("id:agent-app-dock >> id:composer:editor")).toBe(1);
});
