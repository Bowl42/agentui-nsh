// Story-specific native checks for the composer's supported state machine.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-stories.tsx", { width: 640, height: 640, platform: "macos" });

test("Running rejects Enter without follow ups", async () => {
  const app = await start();
  await app.press("text:Run");
  await app.type("id:composer:editor", "One more thing");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Sent: ");
  expect(app.layout("id:composer:submit-glyph")!.width).toBe(14);
  await app.press("label:Stop");
  expect(app.texts()).toContain("Stopped: 1");
});
test("Stopping ignores Escape and disables Stop", async () => {
  const app = await start();
  await app.press("text:Stopping");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("Stopped: 0");
  await expect(app.press("label:Stop")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
});
test("EnterAddsLine sends the newline only when the button is pressed", async () => {
  const app = await start();
  await app.press("text:Newline mode");
  await app.type("id:composer:editor", "First");
  await app.keyboard.press("enter");
  await app.type("id:composer:editor", "Second");
  expect(app.texts()).toContain("Sent: ");
  await app.press("label:Send");
  expect(app.texts()).toContain("Sent: First\nSecond");
});
test("FollowUpQueue sends queue and modifier Enter steers", async () => {
  const app = await start();
  await app.press("text:Queue mode");
  expect(app.accessibility("label:Queue")?.description).toBe("Queue · ⌘-click to steer");
  await app.type("id:composer:editor", "Later");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain('{"interrupt":false,"followUp":"queue","talk":false}');
  await app.type("id:composer:editor", "Now");
  await app.keyboard.press("mod+enter");
  expect(app.texts()).toContain('{"interrupt":true,"followUp":"steer","talk":false}');
});
test("FollowUpSteer sends steer and modifier Enter queues", async () => {
  const app = await start();
  await app.press("text:Steer mode");
  expect(app.accessibility("label:Steer")?.description).toBe("Steer · ⌘-click to queue");
  await app.type("id:composer:editor", "Now");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain('{"interrupt":false,"followUp":"steer","talk":false}');
  await app.type("id:composer:editor", "Later");
  await app.keyboard.press("mod+enter");
  expect(app.texts()).toContain('{"interrupt":true,"followUp":"queue","talk":false}');
});
test("NotDimmed keeps an empty composer's surface fully opaque", async () => {
  const app = await start();
  expect(app.viewStyle("id:composer")?.effectiveOpacity).toBe(1);
});

test("FollowUpModifierClick inverts the queue and ordinary click queues again", async () => {
  const app = await start();
  await app.press("Queue mode");
  await app.type("id:composer:editor", "Now");
  try {
    await app.keyboard.down("ctrl");
  } catch (error) {
    if ((error as { code?: string }).code === "ERR_NSH_TEST_UNSUPPORTED") return;
    throw error;
  }
  await app.hover("label:Queue");
  await app.press("label:Queue");
  await app.keyboard.up("ctrl");
  expect(app.texts()).toContain('{"interrupt":true,"followUp":"steer","talk":false}');
  await app.type("id:composer:editor", "Later");
  await app.press("label:Queue");
  expect(app.texts()).toContain('{"interrupt":false,"followUp":"queue","talk":false}');
});
test("FollowUp keeps Stop and Send at the toolbar end and sends without ending the turn", async () => {
  const app = await start();
  await app.press("Follow ups");
  const stop = app.layout("label:Stop")!,
    send = app.layout("label:Send")!,
    toolbar = app.layout("id:composer:toolbar")!;
  // agentui's: the submit group's 2-point gap between the stop's me-1 and the
  // submit's ms-1 ("10 from the stop"); the TSX library's was 8.
  expect(send.x - stop.x - stop.width).toBe(10);
  expect(toolbar.x + toolbar.width - send.x - send.width).toBe(8);
  expect(app.enabled("label:Send")).toBe(false);
  await app.type("id:composer:editor", "Also check the docs");
  await app.press("label:Send");
  await app.waitFor("Sent: Also check the docs");
  expect(app.shows("label:Stop")).toBe(true);
  await app.press("label:Stop");
  await app.waitFor("Stopped: 1");
});
test("LongText caps the editor at eight lines while retaining all eighty lines", async () => {
  const app = await start();
  await app.press("Long draft");
  await app.waitUntil(() => app.layout("id:composer:editor")!.height > 100);
  expect(app.layout("id:composer:editor")!.height).toBe(208);
  expect(app.value("id:composer:editor")?.split("\n").length).toBe(80);
});
test("KeepsFocus returns to the editor through Send Stop and Stopping", async () => {
  const app = await start();
  await app.press("Send and stop flow");
  await app.type("id:composer:editor", "Run the tests");
  await app.press("label:Send");
  await app.waitFor("label:Stop");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("x");
  await app.keyboard.press("escape");
  await app.waitFor("Stopped: 1");
  expect(app.enabled("label:Stop")).toBe(false);
  await app.keyboard.press("y");
  expect(app.value("id:composer:editor")).toBe("xy");
  await app.waitFor("label:Send");
  await app.keyboard.press("z");
  expect(app.value("id:composer:editor")).toBe("xyz");
  expect(app.texts()).toContain("Stopped: 1");
});
test("Default keeps empty Send unavailable and sends multiline text before Stop", async () => {
  const app = await start();
  expect(app.accessibility("label:Send")?.disabled).toBe(true);
  expect(app.viewStyle("id:composer")?.opacity ?? 1).toBe(1);
  await app.press("Send and stop flow");
  await app.type("id:composer:editor", "Hello");
  await app.keyboard.press("shift+enter");
  await app.type("id:composer:editor", "world");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: Hello\nworld");
  expect(app.value("id:composer:editor")).toBe("");
  await app.waitFor("label:Stop");
  await app.keyboard.press("escape");
  await app.waitFor("Stopped: 1");
  await app.waitFor("label:Send");
});
