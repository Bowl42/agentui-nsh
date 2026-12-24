// Ports the ordered mention and composition interactions to native RichEditor.
import { test, open, expect } from "nsh/test";
test("Mention chooses a native atom and sends text in order", async () => {
  const app = await open("./fixtures/composer-rich.tsx", { width: 640, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "Look at @app");
  expect(app.texts()).toContain("app.test.ts");
  await app.keyboard.press("arrowdown");
  await app.keyboard.press("enter");
  await app.type("id:composer:editor", "please");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: Look at @app.test.ts please");
  await app.keyboard.press("escape");
  await app.keyboard.press("x");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: x");
});
test("rich Composing does not submit and Shift Enter preserves a line", async () => {
  const app = await open("./fixtures/composer-rich.tsx", { width: 640, height: 640, platform: "macos" });
  await app.compose("id:composer:editor", "ni");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: ");
  await app.compose("id:composer:editor", "");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  await app.type("id:composer:editor", "Hello");
  await app.keyboard.press("shift+enter");
  await app.type("id:composer:editor", "world");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: Hello\nworld");
});

test("NotAMention sends an unmatched trigger as plain text", async () => {
  const app = await open("./fixtures/composer-rich.tsx", { width: 640, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "@unknown");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: @unknown");
});

test("composition inside suggestions neither chooses nor sends", async () => {
  const app = await open("./fixtures/composer-rich.tsx", { width: 640, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "@app");
  await app.compose("id:composer:editor", "ni");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: ");
  expect(app.texts()).not.toContain("Sent: app.ts");
  expect(app.shows("role:listbox")).toBe(true);
  await app.compose("id:composer:editor", "");
  await app.keyboard.press("escape");
  await app.keyboard.press("enter");
  // Ending the marked range commits ni on macOS; the headless driver clears it.
  // Both must retain the literal @ trigger rather than an accepted mention atom.
  expect(app.texts().some((text) => /^Sent: @app(?:ni)?$/.test(text))).toBe(true);
});
test("NotAMention rejects embedded email triggers and trailing spaces", async () => {
  const app = await open("./fixtures/composer-rich.tsx", { width: 640, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "sam@example.com");
  expect(app.shows("role:listbox")).toBe(false);
  await app.type("id:composer:editor", " @app ");
  expect(app.shows("role:listbox")).toBe(false);
});

test("Mention announces count and wraps the selected native option before choosing", async () => {
  const app = await open("./fixtures/composer-rich.tsx", { width: 640, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "Look at @app");
  await app.waitFor("2 suggestions");
  expect(app.count("role:option")).toBe(2);
  expect(app.accessibility("role:option[app.ts]")?.selected).toBe(true);
  await app.keyboard.press("down");
  expect(app.accessibility("role:option[app.test.ts]")?.selected).toBe(true);
  await app.keyboard.press("down");
  expect(app.accessibility("role:option[app.ts]")?.selected).toBe(true);
  await app.keyboard.press("up");
  expect(app.accessibility("role:option[app.test.ts]")?.selected).toBe(true);
  await app.keyboard.press("enter");
  expect(app.shows("role:listbox")).toBe(false);
  expect(app.shows("Sent: ")).toBe(true);
  await app.type("id:composer:editor", "please");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: Look at @app.test.ts please");
});
