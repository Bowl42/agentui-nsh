// Ports each of agentui's six questionnaire plays to native controls and keyboard input.
import { expect, open, test } from "nsh/test";
const fixture = "fixtures/questionnaire.tsx";
test("Questionnaire Default: arrow selection stays, multiple answers submit", async () => {
  const app = await open(fixture, { platform: "macos" });
  // Tab through fixture controls to the first native radio.
  await app.wait(30);
  await app.keyboard.press("down");
  await app.wait(200);
  expect(app.accessibility("id:questions")?.checked).toBe("true");
  expect(app.shows("What should we prototype next?")).toBe(true);
  await app.press("Next");
  await app.press("Progress");
  await app.press("Risks");
  await app.press("Next");
  await app.press("Next cycle");
  await app.press("Save answers");
  expect(app.texts()).toContain('{"direction":["questions"],"signals":["progress","risks"],"timing":["cycle"]}');
});
test("Questionnaire Validation: required error, inline Other and optional skip", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("Next");
  expect(app.shows("role:alert")).toBe(true);
  await app.type("id:other", "Tool approvals");
  await app.press("Next");
  await app.press("Skip");
  await app.press("Previous");
  expect(app.shows("What should every progress update include?")).toBe(true);
  await app.press("Previous");
  expect(app.value("id:other")).toBe("Tool approvals");
});
test("Questionnaire Decline: required exit stays left and submits nothing", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.shows("Skip")).toBe(false);
  const a = app.layout("Don't answer")!;
  const b = app.layout("Next")!;
  expect(a.y + a.height / 2).toBe(b.y + b.height / 2);
  expect(a.x + a.width + 16).toBeLessThan(b.x);
  await app.press("Both together");
  await app.wait(200);
  expect(app.shows("What should every progress update include?")).toBe(true);
  expect(app.layout("Previous")!.x).toBeGreaterThan(
    app.layout("Don't answer")!.x + app.layout("Don't answer")!.width + 16,
  );
  await app.press("Don't answer");
  expect(app.texts()).toContain("Declined 1");
  expect(app.texts().some((text) => text.startsWith('{"direction"'))).toBe(false);
});
test("Questionnaire Advance: click advances, number shortcuts do not submit last", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("Numbers");
  await app.press("Question prompts");
  await app.waitFor("Focused: Signals");
  await app.keyboard.press("1");
  await app.waitUntil(() => app.accessibility("Progress")?.checked === "true");
  await app.press("Next");
  await app.waitFor("Focused: Timing");
  await app.keyboard.press("2");
  await app.waitUntil(() => app.accessibility("Next cycle")?.checked === "true");
  expect(app.shows("Save answers")).toBe(true);
  await app.press("Save answers");
  expect(app.texts()).toContain('{"direction":["questions"],"signals":["progress"],"timing":["cycle"]}');
});
test("Questionnaire InDialog: opens with named first question", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("Open questionnaire");
  expect(app.shows("Plan an agent interface")).toBe(true);
  expect(app.texts()).toContain("Question 1 of 3");
});
test("Questionnaire DisabledChoice: disabled plan cannot be selected", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("Single");
  expect(app.accessibility("Enterprise")?.disabled).toBe(true);
  expect(app.texts()).not.toContain("Question 1 of 1");
});
test("Questionnaire letters, Other focus and Enter preserve keyboard flow", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.wait(30);
  await app.keyboard.press("d");
  await app.keyboard.press("t");
  expect(app.value("id:other")).toBe("t");
  await app.clear("id:other");
  await app.type("id:other", "Tool approvals");
  await app.keyboard.press("enter");
  await app.wait(30);
  expect(app.shows("What should every progress update include?")).toBe(true);
  await app.keyboard.press("c");
  expect(app.accessibility("Risks")?.checked).toBe("true");
  await app.keyboard.press("enter");
  await app.wait(30);
  await app.keyboard.press("b");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain('{"direction":["Tool approvals"],"signals":["risks"],"timing":["cycle"]}');
});

test("Questionnaire advance false waits for navigation and Enter on Decline exits", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("Manual");
  await app.press("Question prompts");
  await app.wait(200);
  expect(app.shows("What should we prototype next?")).toBe(true);
  await app.press("Next");
  await app.wait(30);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Declined 1");
});
