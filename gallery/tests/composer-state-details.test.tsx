// Source overview stories use real pickers and caller-supplied recognizer callbacks.
import { open, test, expect } from "nsh/test";
test("Idle shows permissions and model while Send is unavailable", async () => {
  const app = await open("./fixtures/composer-wide.tsx", { platform: "macos", width: 900, height: 640 });
  expect(app.enabled("label:Send")).toBe(false);
  expect(app.shows("label:Permissions: Ask first")).toBe(true);
  expect(app.shows("label:Model: acme")).toBe(true);
});
test("Voice names the recording time and leaves twelve points before Done", async () => {
  const app = await open("./fixtures/composer-live.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("Voice input");
  await app.waitFor("id:composer:recording");
  expect(app.accessibility("id:composer:recording")?.label).toBe("Recording 0:04");
  const cancel = app.layout("label:Cancel recording")!,
    done = app.layout("role:button[Done]")!;
  expect(done.x - cancel.x - cancel.width).toBe(12);
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.value("id:composer:editor") === "Rename the helper to sendFile");
});
test("VoiceDone keeps a transcript editable and Escape cancels a second take", async () => {
  const app = await open("./fixtures/composer-live.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("Voice input");
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === "Rename the helper to sendFile");
  await app.press("Voice input");
  await app.keyboard.press("escape");
  await app.waitFor("Voice input");
  expect(app.value("id:composer:editor")).toBe("Rename the helper to sendFile");
});
test("PasteLongTextNoFiles retains a long text paste without an attachment handler", async () => {
  const app = await open("./fixtures/composer-files.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("No files");
  await app.paste("id:composer:editor", { text: "A long enough text." });
  expect(app.value("id:composer:editor")).toBe("A long enough text.");
});
