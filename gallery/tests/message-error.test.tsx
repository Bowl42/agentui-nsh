// Error countdowns are passive; only explicit actions invoke callbacks.
import { expect, open, test } from "nsh/test";
test("message error countdown never retries on its own", async () => {
  const app = await open("../App.tsx", { clock: { time: 1000 } });
  await app.press("id:page:message-error");
  expect(app.texts()).toContain("Retrying in 1s · attempt 2 of 5");
  await app.clock!.runFor(1500);
  expect(app.texts()).toContain("Retrying… · attempt 2 of 5");
  expect(app.texts()).toContain("Retries 0");
  await app.press("Retry now");
  expect(app.texts()).toContain("Retries 1");
});
test("message error statuses and custom actions preserve labels", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:message-error");
  expect(app.texts()).toContain("Gave up after 5 attempts");
  expect(app.texts()).toContain("Cancelled");
  expect(app.texts()).toContain("No answer came: it may have gone through. Check before trying again.");
  expect(app.texts()).toContain("Stopped after 1 try");
  await app.press("id:error:check");
  expect(app.texts()).toContain("Actions 1");
  expect(app.texts()).toContain("Retries 0");
});

test("message error narrow actions follow the words and share their start", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 1400 });
  await app.press("id:page:message-error");
  const words = app.layout("id:error:narrow:words")!;
  const action = app.layout("id:error:check")!;
  expect(action.y).toBeGreaterThanOrEqual(words.y + words.height);
  expect(Math.abs(action.x - words.x)).toBeLessThan(1);
});
test("Default aligns Continue with the title and invokes each action once", async () => {
  using app = await open("./fixtures/error-stories.tsx", {
    platform: "macos",
    width: 900,
    height: 700,
    clock: { time: 1000 },
  });
  expect(app.texts()).toContain("Retrying in 8s · attempt 2 of 5");
  expect(app.count("role:alert")).toBe(2);
  expect(app.texts()).toContain("The answer above is incomplete. No steps were lost.");
  const title = app.layout("text:The connection dropped")!,
    action = app.layout("role:button[Continue]")!;
  expect(Math.abs(action.y - title.y)).toBeLessThan(1);
  await app.press("Retry now");
  expect(app.texts()).toContain("Retries 1; continues 0");
  await app.press("Continue");
  expect(app.texts()).toContain("Retries 1; continues 1");
});
