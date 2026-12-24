// Story navigation covers keyboard, pointer, root search and the unchanged trigger.
import { open, test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("NestedSuggestions navigates groups without consuming the trigger", async () => {
  const app = await open("./fixtures/composer-nested.tsx", { width: 800, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "Ask @");
  await app.waitFor("role:option[Conversations]");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("Path: conversations");
  expect(app.value("id:composer:editor")).toBe("Ask @");
  expect(app.accessibility("role:option[Release notes]")?.selected).toBe(true);
  await app.type("id:composer:editor", "fla");
  await app.waitFor("role:option[Flaky test]");
  expect(app.shows("role:option[Release notes]")).toBe(false);
  for (let i = 0; i < 3; i++) await app.keyboard.press("backspace");
  await app.waitFor("role:option[Release notes]");
  await app.keyboard.press("backspace");
  await app.waitFor("role:option[Conversations]");
  expect(app.value("id:composer:editor")).toBe("Ask @");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("role:option[app.ts]");
  await app.keyboard.press("left");
  await app.waitFor("role:option[New conversation]");
  await app.keyboard.press("enter");
  await app.waitFor("role:option[Reviewer]");
  await app.keyboard.press("escape");
  await app.waitFor("role:option[Conversations]");
  await app.keyboard.press("escape");
  expect(app.shows("role:listbox[Files]")).toBe(false);
  await app.type("id:composer:editor", " @");
  await app.press("role:option[Files]");
  await app.waitFor("role:option[app.ts]");
  await app.press("label:Back to Files");
  await app.type("id:composer:editor", "rel");
  await app.waitFor("role:option[Release notes]");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain(
    '["Ask @ ",{"type":"mention","id":"release","label":"Release notes","trigger":"@"}," "]',
  );
  await app.type("id:composer:editor", " @");
  await app.waitFor("role:option[New conversation]");
});

test("NestedSuggestionsPhone spans its composer and returns focus after heading presses", async () => {
  const app = await openPhone("./fixtures/composer-nested.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.type("id:composer:editor", "@");
  await app.waitFor("role:option[Conversations]");
  const frame = app.layout("id:composer:frame")!,
    list = app.layout("id:composer:editor:suggestions")!;
  expect(Math.abs(list.width - frame.width)).toBeLessThanOrEqual(2);
  expect(Math.abs(list.x - frame.x)).toBeLessThanOrEqual(1);
  expect(list.y).toBeGreaterThanOrEqual(16);
  await app.press("role:option[Conversations]");
  await app.press("label:Back to Conversations");
  for (const key of ["r", "e", "l"]) await app.keyboard.press(key);
  await app.waitFor("role:option[Release notes]");
});
