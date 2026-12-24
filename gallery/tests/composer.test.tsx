// Native typing, composition and compact interaction regressions.
import { test, open, expect } from "nsh/test";
test("composer keeps Shift Return, sends with Return, then stops", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "Hello");
  await app.keyboard.press("shift+enter");
  await app.type("id:composer:editor", "world");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: Hello\nworld");
  await app.keyboard.press("x");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("Stops: 1");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: x");
  await app.press("label:Stop");
  await app.type("id:composer:editor", "Click");
  await app.press("id:composer:submit");
  await app.keyboard.press("z");
  await app.keyboard.press("escape");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: z");
});
test("compact hint clears for marked text and returns after cancellation", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  const hint = "id:composer:placeholder";
  await app.waitFor(hint);
  const editor = app.layout("id:composer:editor")!;
  // The compact row has four points of padding before the caret.
  expect(Math.round(app.layout(hint)!.x - editor.x)).toBe(8);
  await app.compose("id:composer:editor", "ni");
  expect(app.shows(hint)).toBe(false);
  await app.compose("id:composer:editor", "");
  await app.waitFor(hint);
  expect(app.value("id:composer:editor")).toBe("");
  await app.type("id:composer:editor", "Example");
  expect(app.shows(hint)).toBe(false);
});
test("composer does not send or stop while composing", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  await app.compose("id:composer:editor", "ni");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: ");
  await app.compose("id:composer:editor", "");
  await app.type("id:composer:editor", "Run");
  await app.submit("id:composer:editor");
  await app.compose("id:composer:editor", "ni");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("Stops: 0");
});
test("compact tools sheet attaches a removable chip", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  await app.press("label:Add and settings");
  await app.press("text:Upload files");
  expect(app.texts()).toContain("notes.txt");
  await app.press("label:Remove notes.txt");
  expect(app.texts()).not.toContain("notes.txt");
});
test("compact editor expands on focus and collapses after leaving empty", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  const collapsed = app.layout("id:composer")!.height;
  expect(collapsed).toBe(44);
  await app.type("id:composer:editor", "");
  // agentui's two rows: the text's 40 points and the toolbar's 44 (the TSX
  // library's toolbar was 48).
  expect(app.layout("id:composer")!.height).toBe(84);
  await app.press("label:Add and settings");
  await app.wait(200);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.layout("id:composer")!.height).toBe(84);
  await app.press("id:outside");
  await app.wait(200);
  expect(app.layout("id:composer")!.height).toBe(collapsed);
});
test("TwoRowsPicker retains expansion after dismissing a real picker", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "");
  await app.press("label:Model: acme");
  await app.wait(200);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.layout("id:composer")!.height).toBe(84);
});
test("pressing composer padding forwards focus without changing outside collapse", async () => {
  const app = await open("./fixtures/composer.tsx", { width: 480, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "draft");
  await app.press("id:outside");
  await app.press("id:composer:padding");
  await app.keyboard.press("a");
  expect(app.value("id:composer:editor")).toBe("drafta");
  await app.clear("id:composer:editor");
  await app.press("id:outside");
  await app.waitUntil(() => app.layout("id:composer")?.height === 44);
});
