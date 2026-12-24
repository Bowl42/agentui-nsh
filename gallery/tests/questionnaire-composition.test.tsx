// Tests the source card and description-free compositions through their complete answer flows.
import { expect, open, test } from "nsh/test";
test("InCard keeps progress in the header and submits both required answers", async () => {
  using app = await open("./fixtures/questionnaire-composition.tsx");
  expect(app.texts()).toContain("Question 1 of 2");
  await app.press("Fast model");
  await app.waitUntil(() => app.shows("When should the batch start?"));
  expect(app.texts()).toContain("Question 2 of 2");
  await app.press("Tonight");
  await app.press("Submit");
  expect(app.texts()).toContain('{"direction":["fast"],"timing":["tonight"]}');
});
test("NoDescription has three choices and no single-question progress", async () => {
  using app = await open("./fixtures/questionnaire-composition.tsx");
  await app.press("Switch composition");
  expect(app.shows("What should the agent do next?")).toBe(true);
  expect(app.count("role:radio")).toBe(3);
  expect(app.texts()).not.toContain("Question 1 of 1");
  await app.press("Inspect the codebase");
  await app.press("Submit");
  expect(app.texts()).toContain('{"task":["inspect"]}');
});
