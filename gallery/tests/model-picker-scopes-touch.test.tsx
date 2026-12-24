// Touch-first source stories keep model, effort, scope and destination private until Done.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
const start = () => open("./fixtures/model-picker-scopes.tsx", { platform: "ios", width: 390, height: 844 });
headlessTest("Touch opens a group page and commits model and effort together", async () => {
  const app = await start();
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
headlessTest("TouchCancel discards destination and model", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.press("label:linux-box");
  await app.press("glm");
  await app.press("Cancel");
  expect(app.accessibility("id:picker")?.label).toBe("Model: Agent · Opus · High");
  expect(app.texts().join(" ").includes("place:")).toBe(false);
});
headlessTest("TouchScope returns from its list and commits only on Done", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.press("label:Scope Agent");
  expect(app.shows("Installed on cloud")).toBe(true);
  await app.press("Reviewer");
  await app.waitFor("label:Scope Reviewer");
  expect(app.shows("Team plan")).toBe(false);
  expect(app.texts().join(" ").includes("scope:")).toBe(false);
  await app.press("Done");
  await app.waitFor("text:scope:reviewer");
});
