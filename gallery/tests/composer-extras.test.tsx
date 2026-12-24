// Checks draft retention when requests and voice occupy the composer's place.
import { test, open, expect } from "nsh/test";
test("shelf count updates and kept setting dismisses", async () => {
  const app = await open("./fixtures/composer-extras.tsx", { platform: "macos", width: 640, height: 700 });
  await app.press("Stash a draft");
  expect(app.shows("role:button[Stash 4]")).toBe(true);
  await app.press("Dismiss");
  expect(app.texts()).not.toContain("Full access kept from your last chat.");
});
test("takeover can be set aside without losing the draft", async () => {
  const app = await open("./fixtures/composer-extras.tsx", { platform: "macos", width: 640, height: 700 });
  await app.press("Request soon");
  await app.wait(500);
  expect(app.texts()).toContain("Allow once");
  await app.press("Chat instead");
  await app.type("id:composer:editor", " and continue");
  await app.press("Back to question");
  await app.press("Allow once");
  expect(app.value("id:composer:editor")).toBe("Keep this draft and continue");
});
test("voice mode ends back at the editor", async () => {
  const app = await open("./fixtures/composer-extras.tsx", { platform: "macos", width: 640, height: 700 });
  await app.press("Clear draft");
  await app.press("label:Voice input");
  expect(app.texts()).toContain("Listening");
  await app.press("label:Mute");
  expect(app.texts()).toContain("Muted");
  await app.press("label:End voice mode");
  await app.type("id:composer:editor", "After voice");
  expect(app.value("id:composer:editor")).toBe("After voice");
});
test("conversation composer appends messages and stops streaming", async () => {
  const app = await open("./fixtures/conversation-loop.tsx", { platform: "macos", width: 720, height: 800 });
  await app.press("id:loop-composer:submit");
  await app.type("id:loop-composer:editor", "Check the next example");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Check the next example");
  await app.wait(400);
  await app.press("id:loop-composer:submit");
  expect(app.texts()).toContain("stopped");
  const text = app.texts().join("|");
  await app.wait(400);
  expect(app.texts().join("|")).toBe(text);
});
test("request arriving during typing waits for a pause", async () => {
  const app = await open("./fixtures/composer-extras.tsx", { platform: "macos", width: 640, height: 700 });
  await app.press("Request soon");
  await app.type("id:composer:editor", " and tag it");
  await app.wait(450);
  expect(app.texts()).toContain("A request is waiting · it shows when you pause");
  await app.keyboard.press("2");
  expect(app.value("id:composer:editor")).toBe("Keep this draft and tag it2");
  await app.wait(900);
  expect(app.texts()).toContain("Allow once");
});

test("ShoulderTab fits its shoulder and marks only changed counts", async () => {
  const app = await open("./fixtures/composer-extras.tsx", { platform: "macos", width: 640, height: 700, clock: {} });
  const shelf = app.layout("id:composer:shelf-tab")!,
    frame = app.layout("id:composer:frame")!;
  expect(shelf.width < frame.width).toBe(true);
  expect(shelf.x + shelf.width <= frame.x + frame.width).toBe(true);
  expect(app.shows("id:composer:shelf-tab:pulse")).toBe(false);
  await app.press("Stash a draft");
  await app.waitFor("role:button[Stash 4]");
  expect(app.shows("id:composer:shelf-tab:pulse")).toBe(true);
  await app.waitUntil(() => !app.shows("id:composer:shelf-tab:pulse"));
  expect(app.shows("role:button[Stash 4]")).toBe(true);
});
