// Source desktop scope/place stories: navigation, fold state, search identity and loading.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/model-picker-scopes.tsx", { platform: "macos", width: 800, height: 640 });
test("Default keeps trigger lead, scope rail and ordered group pane", async () => {
  const app = await start();
  expect(app.accessibility("id:picker")?.label).toBe("Model: Agent · Opus · High");
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  expect(app.shows("label:Scope")).toBe(true);
  expect(app.shows("id:model-picker:dot:linux-box")).toBe(true);
  expect(app.shows("Resets in 2h")).toBe(true);
  const pane = app.layout("id:model-picker:pane")!,
    foot = app.layout("id:model-picker:pane-foot")!;
  expect(Math.abs(pane.y + pane.height - foot.y - foot.height) <= 1).toBe(true);
  expect(app.accessibility("label:Agent")?.selected).toBe(true);
  // agentui's places are pressed buttons (`aria-pressed`); the TSX library's were selected.
  expect(app.accessibility("label:Cloud")?.pressed).toBe("true");
  const rail = app.layout("label:Scope")!,
    groups = app.layout("label:Model groups")!,
    places = app.layout("label:Places")!;
  expect(rail.width).toBe(48);
  expect(places.y + places.height <= groups.y).toBe(true);
  expect(app.layout("id:model-picker:trigger-lead")!.width >= app.layout("text:Agent")!.width).toBe(true);
  expect(app.layout("id:model-picker:custom")!.y > app.layout("text:Sonnet")!.y).toBe(true);
  expect(app.shows("label:Another model's id")).toBe(true);
});
test("ScopeAndPlace navigates without choosing a model", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.press("label:Reviewer");
  await app.waitFor("text:scope:reviewer");
  expect(app.shows("Haiku")).toBe(true);
  await app.keyboard.press("ArrowUp");
  await app.waitFor("text:scope:reviewer|scope:agent");
  await app.press("label:linux-box");
  await app.waitFor("glm");
  // agentui's trigger still says the chosen Opus (its value is its own words); the list does not.
  expect(app.shows("role:option[Opus]")).toBe(false);
  expect(app.texts().join(" ").includes("model:")).toBe(false);
});
test("FoldSection switches away from hidden groups and reopens", async () => {
  const app = await start();
  await app.press("id:picker");
  expect(app.accessibility("role:button[Subscriptions]")?.expanded).toBe(true);
  await app.press("label:Subscriptions");
  await app.waitFor("label:Subscriptions 2 groups");
  expect(app.shows("label:Subscriptions · Pro plan")).toBe(false);
  expect(app.shows("gpt")).toBe(true);
  expect(app.accessibility("role:tab[API keys · Acme key]")?.selected).toBe(true);
  expect(app.accessibility("label:Subscriptions 2 groups")?.expanded).toBe(false);
  await app.press("label:Subscriptions 2 groups");
  await app.waitFor("label:Subscriptions · Pro plan");
});
test("SearchEverywhere includes the place in headings and commits its identity", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.type("label:Search models", "glm");
  await app.waitFor("linux-box · Local · Ollama");
  expect(app.shows("text:Sonnet")).toBe(false);
  expect(app.shows("text:qwen")).toBe(false);
  await app.keyboard.press("enter");
  await app.waitFor("text:place:linux-box|model:glm");
  expect(app.shows("label:Search models")).toBe(false);
});
test("PlaceLoading hides other places while showing refresh status", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.press("label:Laptop");
  await app.waitFor("Refreshing models…");
  // agentui's trigger still says the chosen Opus (its value is its own words); the list does not.
  expect(app.shows("role:option[Opus]")).toBe(false);
});

test("Custom model input sends the current scope place and group", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.type("label:Another model's id", "custom-model");
  await app.keyboard.press("enter");
  await app.waitFor("text:custom:custom-model:pro");
  expect(app.shows("label:Search models")).toBe(false);
});
