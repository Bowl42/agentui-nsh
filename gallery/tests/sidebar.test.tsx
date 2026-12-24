// Sidebar source stories: native controls replace browser links and the cookie belongs to the app.
import { test, open, expect } from "nsh/test";
test("Sidebar Default switches workspace and toggles without losing search", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:sidebar");
  await app.wait(200);
  expect(app.count("label:Search chats")).toBe(1);
  await app.press("text:Workspace: acme");
  await app.press("role:menuitem[Example]");
  expect(app.count("text:Workspace: Example")).toBe(1);
  // Menu accessibility disappears before macOS finishes restoring input focus.
  await app.wait(250);
  await app.type("label:Search chats", "example query");
  expect(app.value("label:Search chats")).toBe("example query");
  await app.press("id:sidebar-toggle");
  expect(app.count("id:sidebar")).toBe(0);
  await app.press("id:sidebar-toggle");
  expect(app.count("id:sidebar")).toBe(1);
  expect(app.value("label:Search chats")).toBe("example query");
  await app.keyboard.press("ctrl+b");
  expect(app.count("id:sidebar")).toBe(0);
  await app.keyboard.press("ctrl+b");
  expect(app.value("label:Search chats")).toBe("example query");
});
test("Sidebar CollapsibleIcon keeps named controls and expands", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:sidebar");
  await app.wait(200);
  expect(app.count("role:button[Agents]")).toBe(2);
  await app.press("id:icon-toggle");
  expect(app.count("text:Workspace")).toBe(2);
});
