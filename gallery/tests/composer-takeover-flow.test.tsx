// Request timing, focus and draft retention follow the source takeover stories
// (../agentui/src/stories/composer-takeover.stories.tsx:950-1048, Arriving: the request
// arrives on an app signal via app.host.send("agent-asks"), not a keystroke into the editor).
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-takeover-flow.tsx", { platform: "macos", width: 720, height: 700 });
test("Approval hides the composer retains its files and restores editor focus after deciding", async () => {
  const app = await start();
  await app.host.send("agent-asks");
  await app.waitFor("text:Focus request");
  expect(app.shows("id:composer:editor")).toBe(false);
  expect(app.shows("Needs your approval")).toBe(true);
  await app.press("Stop");
  await app.waitFor("Stopped 1");
  await app.press("Answer");
  await app.waitFor("Answered: use a branch");
  expect(app.value("id:composer:editor")).toBe("Keep the draft");
  expect(app.shows("notes.txt")).toBe(true);
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("Keep the draftx");
});
test("SetAside retains the selected answer draft attachment and focus through repeated visits", async () => {
  const app = await start();
  await app.host.send("agent-asks");
  await app.press("label:Use a branch");
  await app.press("Chat instead");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("Keep the draftx");
  expect(app.shows("notes.txt")).toBe(true);
  await app.press("Back to question");
  expect(app.accessibility("role:radio[Use a branch]")?.checked).toBe("true");
  await app.press("Chat instead");
  expect(app.value("id:composer:editor")).toBe("Keep the draftx");
  await app.press("Back to question");
  await app.press("Answer");
  await app.waitFor("Answered: use a branch");
});
test("ArrivesWhileTyping holds keystrokes until the pause then focuses the undecided request", async () => {
  const app = await start();
  await app.type("id:composer:editor", " and continue");
  await app.host.send("agent-asks");
  expect(app.shows("A request is waiting · it shows when you pause")).toBe(true);
  expect(app.shows("id:request")).toBe(false);
  await app.keyboard.press("2");
  expect(app.value("id:composer:editor")).toBe("Keep the draft and continue2");
  await app.waitFor("text:Focus request");
  expect(app.shows("Answered: use a branch")).toBe(false);
  expect(app.shows("id:composer:editor")).toBe(false);
});
test("BlurReleases reveals the held request without stealing outside focus", async () => {
  const app = await start();
  await app.type("id:composer:editor", "x");
  await app.host.send("agent-asks");
  await app.host.send("focus-outside");
  await app.waitFor("id:request", { timeout: 500 });
  expect(app.shows("Answered: use a branch")).toBe(false);
  await app.keyboard.press("space");
  await app.waitFor("Outside 1");
  expect(app.shows("Focus request")).toBe(false);
});
test("ArrivesWhileIdle reveals and focuses the request without a held hint", async () => {
  const app = await start();
  await app.host.send("agent-asks");
  await app.waitFor("Focus request");
  expect(app.shows("A request is waiting · it shows when you pause")).toBe(false);
});
test("SendReleases reveals the held request without deciding it", async () => {
  const app = await start();
  await app.type("id:composer:editor", "x");
  await app.host.send("agent-asks");
  await app.keyboard.press("enter");
  await app.waitFor("Focus request");
  expect(app.shows("Answered: use a branch")).toBe(false);
  await app.press("Chat instead");
  expect(app.value("id:composer:editor")).toBe("");
});
test("Dark keeps the request in the same composer space and gives it focus", async () => {
  const app = await start();
  const width = app.layout("id:composer")!.width;
  await app.setColorScheme("dark");
  await app.host.send("agent-asks");
  await app.waitFor("Focus request");
  expect(app.layout("id:request")!.width).toBe(width);
});
