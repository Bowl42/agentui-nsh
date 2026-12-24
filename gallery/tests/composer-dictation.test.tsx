// Tap dictation preserves a draft/selection, cancels cleanly and retries failed transcription.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-dictation.tsx", { platform: "macos", width: 640, height: 480 });
test("tapped dictation inserts words and returns typing focus", async () => {
  const app = await start();
  await app.press("label:Voice input");
  await app.waitFor("Listening…");
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === "check acme");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("check acmex");
});
test("dictation replaces the saved selection and Escape preserves a draft", async () => {
  const app = await start();
  await app.type("id:composer:editor", "old draft");
  await app.keyboard.press("mod+a");
  await app.press("label:Voice input");
  await app.waitFor("Listening…");
  await app.keyboard.press("escape");
  expect(app.value("id:composer:editor")).toBe("old draft");
  expect(app.texts()).toContain("Cancelled: 1");
  await app.keyboard.press("mod+a");
  await app.press("label:Voice input");
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === "check acme");
});
test("transcription failure retains the take for retry", async () => {
  const app = await start();
  await app.press("Fail next transcription");
  await app.press("label:Voice input");
  await app.press("Done");
  await app.waitFor("Transcription failed");
  expect(app.value("id:composer:editor")).toBe("");
  await app.press("Retry");
  await app.waitUntil(() => app.value("id:composer:editor") === "check acme");
});
test("Denied announces permission settings and Dismiss returns to typing", async () => {
  const app = await start();
  await app.press("Deny microphone");
  await app.press("label:Voice input");
  await app.waitFor("role:alert");
  expect(app.texts()).toContain("Microphone access is off: allow it in system settings");
  expect(app.shows("label:Voice input")).toBe(true);
  await app.press("Dismiss");
  await app.waitUntil(() => !app.shows("role:alert"));
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("x");
});
test("NoMicrophone announces the missing device and typing dismisses it", async () => {
  const app = await start();
  await app.press("Remove microphone");
  await app.press("label:Voice input");
  await app.waitFor("role:alert");
  expect(app.texts()).toContain("No microphone found");
  await app.keyboard.press("x");
  await app.waitUntil(() => !app.shows("role:alert"));
  expect(app.value("id:composer:editor")).toBe("x");
});
test("FocusAfterCancel restores the caret after the retained draft", async () => {
  const app = await start();
  await app.type("id:composer:editor", "Note: ");
  await app.press("label:Voice input");
  await app.waitFor("Done");
  await app.press("Cancel recording");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("Note: x");
});
test("FocusAfterEscape cancels from Done and restores editor typing", async () => {
  const app = await start();
  await app.press("label:Voice input");
  await app.waitFor("Done");
  await app.keyboard.press("escape");
  await app.waitFor("Cancelled: 1");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("x");
});
test("TranscriptionFailed focuses Retry and keyboard activation keeps the take", async () => {
  const app = await start();
  await app.press("Fail next transcription");
  await app.press("label:Voice input");
  await app.waitFor("Done");
  await app.keyboard.press("enter");
  await app.waitFor("role:alert");
  expect(app.texts()).toContain("Transcription failed");
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.value("id:composer:editor") === "check acme");
});
test("FocusAfterFailure cancels Retry and restores the empty editor", async () => {
  const app = await start();
  await app.press("Fail next transcription");
  await app.press("label:Voice input");
  await app.waitFor("Done");
  await app.press("Done");
  await app.waitFor("Retry");
  await app.press("Cancel recording");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("x");
  expect(app.shows("role:alert")).toBe(false);
});
test("Tapped announces recording time and Done inserts at the caret", async () => {
  const app = await start();
  expect(app.shows("Choose microphone")).toBe(false);
  await app.press("label:Voice input");
  await app.waitFor("id:composer:recording");
  expect(app.accessibility("id:composer:recording")?.label?.startsWith("Recording 0:0")).toBe(true);
  expect(app.layout("id:composer:recording:wave")!.width).toBe(96);
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.value("id:composer:editor") === "check acme");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("check acmex");
});
test("TappedInADraft keeps the draft below the recording meter and appends words", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  await app.press("label:Voice input");
  await app.waitFor("id:composer:recording");
  expect(app.value("id:composer:editor")).toBe("hello world");
  expect(app.layout("id:composer:recording")!.y < app.layout("id:composer:editor")!.y).toBe(true);
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === "hello world check acme");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("hello world check acmex");
});
test("TranscriptionFailedInADraft retains the words and retries into the saved caret", async () => {
  const app = await start();
  await app.press("Fail next transcription");
  await app.type("id:composer:editor", "hello world");
  await app.press("label:Voice input");
  await app.press("Done");
  await app.waitFor("role:alert");
  expect(app.value("id:composer:editor")).toBe("hello world");
  await app.press("Retry");
  await app.waitUntil(() => app.value("id:composer:editor") === "hello world check acme");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("hello world check acmex");
});
test("LiveListening keeps the listening label until recognizer words arrive", async () => {
  const app = await start();
  await app.press("label:Voice input");
  await app.waitFor("Listening…");
  expect(app.shows("id:composer:recording")).toBe(true);
  expect(app.value("id:composer:editor")).toBe("");
  await app.press("Cancel recording");
});
test("an empty full composer shows the mic beside the send button; one line puts the mic in its place", async () => {
  const app = await start();
  expect(app.shows("label:Voice input")).toBe(true);
  expect(app.shows("id:composer:submit")).toBe(true);
  const line = await open("./fixtures/composer-dictation.tsx", { platform: "macos", width: 400, height: 480 });
  expect(line.shows("label:Voice input")).toBe(true);
  expect(line.shows("id:composer:submit")).toBe(false);
});
