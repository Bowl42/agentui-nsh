// Native iOS picker stories: real device geometry, no headless viewport or module overrides.
// Run with node scripts/test-ios.ts from the repository root.
import { test, open, expect } from "nsh/test";

// Phone picker commits, labels and footer behavior.
const startPicker = () => open("./fixtures/composer-select-phone.tsx");
test("Phone commits a choice and Done dismisses without another choice", async () => {
  const app = await startPicker();
  await app.press("id:phone-picker");
  await app.waitFor("role:option");
  const close = app.layout("role:button[Done]")!;
  const first = app.layout("role:option >> nth=0")!;
  expect(first.y >= close.y + close.height).toBe(true);
  await app.press("role:option[Plan]");
  await app.waitFor("Chosen: plan");
  await app.waitUntil(() => app.count("role:option") === 0);
  await app.press("id:phone-picker");
  await app.waitFor("Done");
  await app.press("Done");
  await app.waitUntil(() => app.count("role:option") === 0);
  expect(app.texts()).toContain("Chosen: plan");
});
test("ModePickerLabels uses caller title, trigger and Done words", async () => {
  const app = await startPicker();
  expect(app.shows("label:Access: Ask first")).toBe(true);
  await app.press("id:labels-picker");
  await app.waitFor("label:Access choices");
  await app.press("Finish");
  await app.waitUntil(() => app.count("role:option") === 0);
});
test("PhoneModeFooter stays below the choices and its action retains the sheet", async () => {
  const app = await startPicker();
  await app.press("id:labels-picker");
  await app.waitFor("id:picker-footer");
  const row = app.layout("role:option[Plan]")!;
  const footer = app.layout("id:picker-footer")!;
  expect(footer.y >= row.y + row.height).toBe(true);
  await app.press("Learn more");
  expect(app.texts()).toContain("Learned: 1");
  expect(app.shows("role:option[Plan]")).toBe(true);
});

// Touch-page transactions keep choices private until Done.
const startScopes = () => open("./fixtures/model-picker-scopes.tsx");
test("Touch opens a group page and commits model and effort together", async () => {
  const app = await startScopes();
  await app.press("id:picker");
  await app.waitFor("label:Scope Agent");
  expect(app.shows("Cancel")).toBe(true);
  expect(app.layout("label:Pro plan")!.height >= 44).toBe(true);
  const scopeRow = app.layout("label:Scope Agent")!,
    search = app.layout("label:Search models")!,
    places = app.layout("label:Places")!;
  expect(scopeRow.y + scopeRow.height <= search.y).toBe(true);
  expect(search.y + search.height <= places.y).toBe(true);
  await app.press("label:Pro plan");
  await app.waitFor("Signed in as sam@example.com");
  expect(app.shows("Resets in 2h")).toBe(true);
  await app.press("Sonnet");
  expect(app.texts().join(" ").includes("model:")).toBe(false);
  expect(app.count("role:radio")).toBe(3);
  await app.press("label:Low");
  expect(app.accessibility("label:Low")?.checked).toBe("true");
  expect(app.texts().join(" ").includes("effort:")).toBe(false);
  await app.press("Done");
  await app.waitFor("text:model:sonnet|effort:low");
  expect(app.accessibility("id:picker")?.label).toBe("Model: Agent · Sonnet · Low");
});
test("TouchCancel discards destination and model", async () => {
  const app = await startScopes();
  await app.press("id:picker");
  await app.press("label:linux-box");
  await app.press("glm");
  await app.press("Cancel");
  expect(app.accessibility("id:picker")?.label).toBe("Model: Agent · Opus · High");
  expect(app.texts().join(" ").includes("place:")).toBe(false);
});
test("TouchScope returns from its list and commits only on Done", async () => {
  const app = await startScopes();
  await app.press("id:picker");
  await app.press("label:Scope Agent");
  await app.press("Reviewer");
  await app.waitFor("label:Scope Reviewer");
  expect(app.shows("Team plan")).toBe(false);
  expect(app.texts().join(" ").includes("scope:")).toBe(false);
  await app.press("Done");
  await app.waitFor("text:scope:reviewer");
});

// Earlier phone stories follow the newer touch-page transaction: selection commits on Done.
test("Phone navigates group cards and dismisses its full page with Done", async () => {
  const app = await open("./fixtures/model-picker-recent.tsx");
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  await app.press("label:Other");
  await app.waitFor("role:option[Other model]");
  expect(app.shows("Done")).toBe(true);
  await app.press("Done");
  await app.waitUntil(() => !app.shows("label:Search models"));
  expect(app.shows("Chosen: large")).toBe(true);
});
test("OneGroupPhone opens its four models directly and stages selection until Done", async () => {
  const app = await open("./fixtures/model-picker-navigation.tsx");
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  expect(app.count("role:option")).toBe(4);
  expect(app.count("role:tab")).toBe(0);
  await app.press("role:option[Beta lite · 100k]");
  expect(app.shows("text:model:beta-lite")).toBe(false);
  await app.press("Done");
  await app.waitFor("text:model:beta-lite");
});
