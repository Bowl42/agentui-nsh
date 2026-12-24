// State changes in launch, usage, voice, auth and connections; all content is fictional.
import { test, open, expect } from "nsh/test";
test("launch editing and exclusion stay caller owned", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:agent-launch");
  await app.press("role:button[Edit]");
  await app.type("label:Title", " updated");
  await app.press("role:button[Done]");
  expect(app.count("text:Review the example app updated")).toBe(1);
  await app.press("role:checkbox[Start Review the example app updated]");
  expect(app.accessibility("role:checkbox[Start Review the example app updated]")?.checked).toBe("false");
});
test("usage disclosure keeps unknown amounts and provenance", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:usage-summary");
  await app.press("role:button[Usage · ≈ $1.20 Estimated · 200 credits Not reconciled]");
  expect(app.count("text:Execution")).toBe(1);
  await app.press("label:About Input");
  await app.wait(200);
  expect(app.count("text:Example price list")).toBe(1);
  await app.keyboard.press("escape");
});
test("usage breakdown actions work", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:usage-meter");
  await app.press("id:usage-breakdown");
  await app.wait(200);
  await app.press("role:button[Compact older messages]");
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("text:Compacted")).toBe(1);
});
test("voice interrupt mute and end callbacks", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:voice-mode");
  await app.press("role:button[Interrupt]");
  expect(app.count("text:Listening")).toBe(1);
  await app.press("role:button[Mute] >> nth=0");
  expect(app.count("text:Muted")).toBe(1);
  await app.press("role:button[End voice mode] >> nth=0");
  expect(app.count("text:Ended")).toBe(1);
});
test("auth errors preserve the form", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:auth-page");
  await app.type("label:Email", "sam@example.com");
  await app.press("role:button[Continue]");
  expect(app.count("text:Check the details and try again.")).toBe(1);
  expect(app.count("label:Email")).toBe(1);
});
test("connection selection shows reason and retry works", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:connection");
  // agentui's row is named by its text (its label, status and reason), not "label, status".
  await app.press("role:button[Example service Rejected Access was refused.]");
  expect(app.count("text:Check the connection settings")).toBe(1);
  await app.press("role:button[Retry]");
  expect(app.count("text:Retried")).toBe(1);
});

test("preview browsing pauses follow and minimize restores", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:picture-in-picture");
  // agentui has no Previous/Next buttons: its dots name each item ("2 of 2: …"); the
  // TSX library's "Next preview" was its own.
  await app.press("role:button[2 of 2: Example command]");
  expect(app.count("text:Checking the app")).toBe(1);
  await app.press("role:button[Follow]");
  expect(app.count("text:Example page")).toBe(1);
  await app.press("role:button[Minimize]");
  await app.wait(250);
  await app.press("role:button[Show the preview: Example page]");
  await app.wait(250);
  await app.press("role:button[Expand]");
  expect(app.count("text:Expanded page")).toBe(1);
  await app.press("role:button[Close]");
  expect(app.count("id:pip")).toBe(0);
});
test("QR uses a generic accessible name", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:qr-code");
  expect(app.count("role:image[QR code]")).toBe(2);
  expect(app.count("role:image[Example code]")).toBe(1);
});
