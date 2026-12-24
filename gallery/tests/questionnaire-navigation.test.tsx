// Native step arrows must yield to both standalone text answers and inline Other inputs.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
test("step arrows navigate choices but remain text arrows inside Other", async () => {
  const app = await open("./fixtures/questionnaire.tsx", { platform: "macos", width: 700, height: 700 });
  await app.wait(32);
  await app.keyboard.press("ctrl+m");
  await app.keyboard.press("b");
  await app.keyboard.press("right");
  await app.waitFor("Question 2 of 3");
  expect(app.accessibility("role:progressbar")?.value).toBe("Question 2 of 3");
  await app.keyboard.press("left");
  await app.waitFor("Question 1 of 3");
  await app.type("id:other", "abc");
  await app.keyboard.press("left");
  await app.keyboard.press("right");
  expect(app.shows("Question 1 of 3")).toBe(true);
  expect(app.value("id:other")).toBe("abc");
  await app.keyboard.press("enter");
  await app.waitFor("Question 2 of 3");
});
test("SeveralQuestionsPhone places the primary above aligned forty-four-point secondary actions", async () => {
  const app = await openPhone("./fixtures/composer-takeover-questions.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("role:radio[Open a PR]");
  await app.waitFor("Question 2 of 4");
  const primary = app.layout("role:button[Next]")!,
    progress = app.layout("role:progressbar")!;
  expect(primary.width > 300).toBe(true);
  expect(primary.height).toBe(44);
  for (const label of ["Previous", "Skip", "Dismiss"]) {
    const button = app.layout(`role:button[${label}]`)!;
    expect(button.height).toBe(44);
    expect(primary.y + primary.height <= button.y).toBe(true);
    expect(Math.abs(button.y + button.height / 2 - progress.y - progress.height / 2)).toBeLessThanOrEqual(1);
  }
  expect(app.accessibility("role:progressbar")?.value).toBe("Question 2 of 4");
});

test("step arrows leave standalone text answers editable", async () => {
  const app = await open("./fixtures/composer-takeover-questions.tsx", { platform: "macos", width: 700, height: 760 });
  await app.press("role:radio[Open a PR]");
  await app.waitFor("Question 2 of 4");
  // agentui's: an optional question neither answered nor skipped stays on Next ("Choose an
  // answer or skip this question."), so the way on from it is Skip.
  await app.press("Skip");
  await app.waitFor("Focused notes");
  await app.type("label:Anything to add to the release notes?", "abc");
  await app.keyboard.press("left");
  await app.keyboard.press("right");
  expect(app.shows("Question 3 of 4")).toBe(true);
  expect(app.value("label:Anything to add to the release notes?")).toBe("abc");
});
