// Source Phone thread checks reading type and the compact Add/settings plus microphone controls.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part name (`agent-app-header`) where the TSX library had `app-header`.
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("Screens Phone starts with 16 point message text and compact voice/settings controls", async () => {
  const app = await open("fixtures/shell-thread-phone.tsx", { platform: "ios", width: 390, height: 844 });
  expect(app.spanStyle("text:Check the example configuration.").fontSize).toBe(16);
  expect(app.count("role:button[Add and settings]")).toBe(1);
  expect(app.count("role:button[Voice input]")).toBe(1);
  expect(app.count("role:button[Options]")).toBe(0);
  const text = app.layout("text:Check the example configuration.")!;
  expect(text.y).toBeGreaterThanOrEqual(app.layout("id:agent-app-header")!.y + 48);
});
