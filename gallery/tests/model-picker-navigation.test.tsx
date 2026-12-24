// Search, thinking and small-list keyboard stories use the same native picker.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/model-picker-navigation.tsx", { platform: "macos", width: 800, height: 700 });
test("Loading keeps model rows available while the refreshing row survives search", async () => {
  const app = await start();
  await app.press("Loading");
  await app.press("id:picker");
  expect(app.shows("role:option[Alpha · 400k]")).toBe(true);
  expect(app.layout("id:model-picker:refreshing")!.height).toBe(app.layout("role:button[Manage models]")!.height);
  await app.type("label:Search models", "beta");
  expect(app.shows("Refreshing models…")).toBe(true);
});
test("Search lists matching models across groups and reports the filtered count", async () => {
  const app = await start();
  await app.press("Many");
  await app.press("id:picker");
  await app.type("label:Search models", "beta");
  expect(app.count("role:option")).toBe(3);
  expect(app.shows("3 of 5")).toBe(true);
  expect(app.shows("text:Acme")).toBe(true);
  expect(app.shows("text:Local")).toBe(true);
  expect(app.shows("role:option[Local Beta · 32k]")).toBe(true);
  await app.clear("label:Search models");
  expect(app.accessibility("role:tab[Acme]")?.selected).toBe(true);
});
test("SearchChoose selects the first matching result with Enter", async () => {
  const app = await start();
  await app.press("Many");
  await app.press("id:picker");
  await app.type("label:Search models", "beta");
  await app.keyboard.press("enter");
  await app.waitFor("text:model:beta");
  expect(app.shows("label:Search models")).toBe(false);
});
test("OneGroupSearch excludes the group name and retains model details", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.type("label:Search models", "beta");
  expect(app.count("role:option")).toBe(2);
  expect(app.shows("2 of 4")).toBe(true);
  expect(app.shows("role:option[Beta · 200k]")).toBe(true);
  await app.clear("label:Search models");
  await app.type("label:Search models", "acme");
  expect(app.count("role:option")).toBe(0);
});
test("ThinkingKeys changes steps until typed query gives arrows back to the caret", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.keyboard.press("right");
  await app.waitFor("text:effort:max");
  expect(app.shows("Thinking: Max")).toBe(true);
  await app.keyboard.press("left");
  await app.keyboard.press("left");
  await app.waitFor("text:effort:medium");
  await app.type("label:Search models", "b");
  await app.keyboard.press("left");
  expect(app.shows("text:effort:medium")).toBe(true);
});
test("FewModels has no search or rail and selects from the focused native list", async () => {
  const app = await start();
  await app.press("Few");
  await app.press("id:picker");
  expect(app.shows("label:Search models")).toBe(false);
  expect(app.count("role:tab")).toBe(0);
  expect(app.shows("text:Acme")).toBe(true);
  expect(app.shows("text:Local")).toBe(true);
  await app.keyboard.press("left");
  await app.waitFor("text:effort:medium");
  for (let i = 0; i < 4; i++) await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("text:model:local-beta");
});
test("ThinkingFollowsHighlight previews steps while pointer movement restores the chosen model", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.type("label:Search models", "beta");
  const thinking = () => app.accessibility("role:adjustable[Thinking: High]")?.value;
  await app.waitUntil(() => thinking() === "2");
  expect(thinking()).toBe("2");
  await app.keyboard.press("down");
  await app.waitUntil(() => app.count("role:adjustable") === 0);
  expect(app.count("role:adjustable")).toBe(0);
  await app.hover("role:option[Beta · 200k]");
  await app.waitUntil(() => thinking() === "3");
  expect(thinking()).toBe("3");
});
test("OneGroup lists models directly and previews each highlighted models steps", async () => {
  const app = await start();
  await app.press("id:picker");
  expect(app.count("role:tab")).toBe(0);
  expect(app.count("role:option")).toBe(4);
  expect(app.shows("text:Acme")).toBe(true);
  expect(app.shows("role:option[Alpha · 400k]")).toBe(true);
  await app.keyboard.press("down");
  expect(app.accessibility("role:adjustable[Thinking: High]")?.value).toBe("2");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("text:model:beta-lite");
});
test("OneGroupKeys changes thinking without a rail then moves through models", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.keyboard.press("right");
  await app.waitFor("text:effort:max");
  expect(app.count("role:tab")).toBe(0);
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("text:model:beta-lite");
});

test("Thinking aligns its 32 point row and speaks the default and maximum steps", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.waitFor("label:Thinking: High");
  const row = app.layout("id:model-effort:row")!,
    heading = app.layout("id:model-effort:row >> text:Thinking")!,
    track = app.layout("id:model-effort:track")!;
  expect(row.height).toBe(32);
  expect(app.spanStyle("text:Thinking")?.fontSize).toBe(13);
  expect(app.spanStyle("text:Thinking")?.fontWeight).toBe(500);
  expect(Math.abs(heading.y + heading.height / 2 - track.y - track.height / 2) < 1).toBe(true);
  await app.keyboard.press("left");
  await app.waitFor("label:Thinking: Medium, the default");
  // agentui's slider is the next stop after the search (cmdk's list takes no focus); the TSX
  // library's own list was a stop between them.
  await app.keyboard.press("tab");
  await app.keyboard.press("end");
  await app.waitFor("label:Thinking: Max");
  await app.keyboard.press("escape");
  await app.waitFor("label:Model: Alpha · Max");
});
