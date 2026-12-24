// Covers each source usage-summary story through native disclosure and text semantics.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/usage-summary-stories.tsx", { platform: "macos", width: 900, height: 640 });
test("Default keeps units separate and discloses unknown, missing and provenance", async () => {
  const app = await start();
  const label = "Usage · ≈ $1.16 Estimated · 320 credits Not reconciled";
  await app.waitFor(label);
  expect(app.shows("Code execution")).toBe(false);
  await app.press(label);
  await app.waitFor("Code execution");
  expect(app.texts()).toContain("Unknown");
  expect(app.texts()).toContain("14 searches No price");
  expect(app.texts()).toContain("No price for Web search");
  expect(app.texts().some((text) => text === "$0")).toBe(false);
  await app.press("label:About Input tokens");
  await app.waitFor("Example price list");
  expect(app.texts()).toContain("Cached input not reported yet.");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("Example price list"));
});
test("Running announces partial totals", async () => {
  const app = await start();
  await app.press("Running");
  await app.waitFor("So far · $0.42 Partial");
});
test("Unknown is never zero and has no disclosure action", async () => {
  const app = await start();
  await app.press("Unknown");
  await app.waitFor("Usage · Unknown");
  // agentui keeps the summary a button, disabled without details: the five story buttons and it.
  expect(app.count("role:button")).toBe(6);
  expect(app.accessibility("role:button[Usage · Unknown]")!.disabled).toBe(true);
  expect(app.texts().some((text) => text.includes("$0"))).toBe(false);
});
test("Empty explicitly says no usage yet", async () => {
  const app = await start();
  await app.press("Empty");
  await app.waitFor("Usage · No usage yet");
  // agentui keeps the summary a button, disabled without details: the five story buttons and it.
  expect(app.count("role:button")).toBe(6);
  expect(app.accessibility("role:button[Usage · No usage yet]")!.disabled).toBe(true);
});
test("InATurnsDetails opens rows with completeness labels", async () => {
  const app = await start();
  await app.press("InATurnsDetails");
  await app.press("id:turn-info");
  await app.waitFor("Image generation");
  expect(app.texts()).toContain("320 credits Not reconciled");
});
