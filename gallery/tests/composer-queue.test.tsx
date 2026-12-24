// Tests controlled queue callbacks, cancellation and manager selection.
import { test, open, expect } from "nsh/test";
test("queue reorders and cancels editing without changing the message", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:composer-queue");
  await app.press("text:3 more");
  await app.press("id:queue:two >> label:Move to top");
  expect(app.texts()).toContain("Order: two,one,three,four");
  await app.press("id:queue:two >> label:Edit");
  await app.type("id:composer:editor", " changed");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("Run the tests");
  expect(app.texts()).not.toContain("Run the tests changed");
  await app.press("id:queue:two >> label:Edit");
  await app.type("id:composer:editor", " again");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Run the tests again");
  expect(app.texts()).toContain("Order: two,one,three,four");
});
test("queue manager filters, removes a selection, and resumes", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:composer-queue");
  await app.press("role:button[Manage queue]");
  await app.type("label:Filter", "Run the tests");
  await app.press("label:Select message 2");
  await app.press("text:Remove");
  expect(app.texts()).toContain("No messages match");
  await app.keyboard.press("escape");
  await app.press("text:Pause queue");
  expect(app.texts()).toContain("Queue paused");
  await app.press("text:Resume");
  expect(app.texts()).toContain("3 queued");
});
test("queue Alt arrows reorder the focused item repeatedly", async () => {
  const app = await open("./fixtures/composer-queue.tsx", { width: 900, height: 700, platform: "macos" });
  await app.press("text:3 more");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("alt+down");
  expect(app.texts()).toContain("Order: two,one,three,four");
  await app.keyboard.press("alt+down");
  expect(app.texts()).toContain("Order: two,three,one,four");
});
