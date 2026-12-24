// Source large dimensions and composition focus behavior, including editable code content.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/input-group-variants.tsx";
test("large input group keeps a 44 point frame around its editable value", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.layout("id:large")!.height).toBe(44);
  expect(app.layout("id:email")!.height).toBe(32);
  expect(app.value("id:email")).toBe("sam@example.com");
});
test("input addons preserve field metadata and both ends focus the editor", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.accessibility("id:url")?.name).toBe("Website URL");
  // agentui's field description is not associated with the control (plain HTML): no description.
  expect(app.accessibility("id:username")?.description).toBeUndefined();
  await app.press("text:https://");
  await app.keyboard.press("a");
  await app.press("text:.com");
  await app.keyboard.press("b");
  expect(app.value("id:url")).toBe("ab");
  const prefix = app.layout("text:https://")!,
    input = app.layout("id:url")!,
    suffix = app.layout("text:.com")!;
  expect(prefix.x + prefix.width).toBeLessThanOrEqual(input.x);
  expect(input.x + input.width).toBeLessThanOrEqual(suffix.x);
});
test("keycap addons keep shortcuts visible and forward presses to their editors", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("text:⌘K");
  await app.keyboard.press("a");
  expect(app.value("id:commands")).toBe("a");
  await app.press("text:Ctrl");
  await app.keyboard.press("b");
  expect(app.value("id:ask")).toBe("b");
  expect(app.texts()).toContain("Enter");
});
test("code input group keeps header above multiline editor and footer below", async () => {
  const app = await open(fixture, { platform: "macos" });
  const header = app.layout("id:code-header")!,
    input = app.layout("id:code")!,
    footer = app.layout("id:code-footer")!;
  expect(header.y + header.height).toBeLessThanOrEqual(input.y);
  expect(input.y + input.height).toBeLessThanOrEqual(footer.y);
  expect(input.height).toBeGreaterThanOrEqual(160);
  await app.press("text:input.json");
  await app.keyboard.press("a");
  await app.keyboard.press("shift+enter");
  await app.keyboard.press("b");
  expect(app.value("id:code")).toBe("a\nb");
});
