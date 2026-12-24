// Source Thread checks bounded conversation/composer columns and the small plus on the project-count line.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-panel`) and default labels (`Add project`,
// `Close`); agentui's group add button is 24pt (`w-6 justify-end pe-1 right-1`), so its plus
// glyph (4pt in from the button's trailing edge) aligns to the trailing edge of the project's count.
test("Screens Thread aligns the conversation and composer and places Add on the count line", async () => {
  const app = await open("fixtures/shell-thread-screen.tsx", { platform: "macos", width: 1280, height: 900 });
  const code = app.layout("id:screen-code")!,
    composer = app.layout("id:composer:frame")!;
  expect(code.width).toBeLessThanOrEqual(752);
  expect(Math.abs(code.x - composer.x)).toBeLessThanOrEqual(1);
  expect(Math.abs(code.width - composer.width)).toBeLessThanOrEqual(1);
  const add = app.layout("role:button[Add project]")!,
    count = app.layout("role:button[app] >> text:12")!;
  expect(add.width).toBe(24);
  expect(Math.abs(add.x + add.width - 4 - count.x - count.width)).toBeLessThanOrEqual(2);
  expect(app.count("label:Conversation")).toBe(1);
});
test("Screens Preview displays an inline web page beside the retained conversation draft", async () => {
  const app = await open("fixtures/shell-preview-screen.tsx", { platform: "macos", width: 1280, height: 900 });
  expect(app.layout("id:agent-app-panel")!.width).toBe(600);
  expect(app.value("id:browser-address")).toBe("https://example.com/");
  expect(app.layout("id:browser-web")!.height).toBeGreaterThan(200);
  await app.type("id:composer:editor", "Keep the draft");
  await app.press("role:tab[app.ts]");
  expect(app.texts()).toContain("export const name = 'acme';");
  await app.press("role:button[Close]");
  expect(app.count("id:browser-web")).toBe(0);
  expect(app.value("id:composer:editor")).toBe("Keep the draft");
  await app.press("role:button[Preview]");
  expect(app.accessibility("role:tab[app.ts]")?.selected).toBe(true);
});
