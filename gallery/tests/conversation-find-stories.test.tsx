// Ports controlled visibility and custom labels from the conversation-find plays.
import { expect, open, test } from "nsh/test";
const story = () => open("./fixtures/find-stories.tsx", { platform: "macos", width: 1000, height: 700 });
test("Controlled external toggle focuses search and close notifies the owner", async () => {
  using app = await story();
  await app.press("External find");
  for (const key of "acme") await app.keyboard.press(key);
  // agentui's labels: "1 of 2", "Close find", "No results" (its ConversationFind's defaults).
  expect(app.texts()).toContain("1 of 2");
  await app.press("Close find");
  expect(app.count("id:conversation-find-input")).toBe(0);
  expect(app.texts()).toContain("Changed false");
});
test("Labels supply search placeholder match counts and enabled navigation", async () => {
  using app = await story();
  await app.press("Custom labels");
  await app.press("Search messages");
  expect(app.accessibility("id:conversation-find-input")?.name).toBe("Search messages");
  expect(app.count("text:Search messages")).toBe(1);
  for (const key of "amberneedle") await app.keyboard.press(key);
  expect(app.texts()).toContain("1 among 1");
  expect(app.enabled("Earlier hit")).toBe(true);
  expect(app.enabled("Later hit")).toBe(true);
  expect(app.shows("Close finder")).toBe(true);
});
