// Source loading, failed and unmatched searches keep query text and announce their state.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-suggestion-states.tsx", { platform: "macos", width: 640, height: 480 });
test("SuggestionStates announces loading without selectable options", async () => {
  const app = await start();
  await app.press("Loading");
  await app.type("id:composer:editor", "@app");
  await app.waitFor("role:listbox");
  expect(app.texts()).toContain("Loading…");
  expect(app.shows("role:option[app.ts]")).toBe(false);
  await app.press("Ready");
  await app.waitFor("role:option[app.ts]");
});
test("SuggestionsFailed announces the caller error inside the suggestion list", async () => {
  const app = await start();
  await app.press("Failed");
  await app.type("id:composer:editor", "@app");
  await app.waitFor("role:listbox");
  expect(app.texts()).toContain("Search failed. Try again.");
  expect(app.shows("role:option[app.ts]")).toBe(false);
});
test("NoSuggestions announces no matches and Enter sends the unmatched query", async () => {
  const app = await start();
  await app.type("id:composer:editor", "@zzz");
  await app.waitFor("No matches");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: @zzz");
  expect(app.shows("role:listbox")).toBe(false);
});
test("ExecuteOnSelect runs commands at the caret without sending and preserves ordinary atoms", async () => {
  const app = await start();
  await app.type("id:composer:editor", "Then /cl");
  await app.waitFor("role:listbox[Commands]");
  expect(app.count("role:option")).toBe(1);
  await app.keyboard.press("enter");
  await app.waitFor("Executed: clear; Stops: 0");
  expect(app.texts()).toContain("Sent: ");
  expect(app.shows("role:listbox")).toBe(false);
  await app.type("id:composer:editor", "go /");
  await app.press("role:option[compact]");
  await app.waitFor("Executed: clear,compact; Stops: 0");
  await app.type("id:composer:editor", "/rev");
  await app.keyboard.press("enter");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: Then go review ");
  expect(app.texts()).toContain("Executed: clear,compact; Stops: 0");
});
test("MentionKeys chooses by Tab and pointer while Escape preserves a running turn", async () => {
  const app = await start();
  await app.type("id:composer:editor", "@read");
  await app.waitFor("role:listbox[Files]");
  await app.keyboard.press("tab");
  await app.type("id:composer:editor", "#");
  await app.waitFor("role:listbox[Conversations]");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:listbox"));
  await app.type("id:composer:editor", "fla");
  expect(app.shows("role:listbox")).toBe(false);
  await app.type("id:composer:editor", " #fla");
  await app.press("role:option[Flaky test]");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: README.md #fla Flaky test ");
  expect(app.texts()).toContain("Executed: ; Stops: 0");
});
