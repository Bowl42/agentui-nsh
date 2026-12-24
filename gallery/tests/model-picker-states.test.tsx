// Availability, recovery and async pin states from source model-picker-states stories.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/model-picker-states.tsx", { platform: "macos", width: 800, height: 640 });
test("DisabledReason is visible, named and cannot be chosen", async () => {
  const app = await start();
  await app.press("id:model-state");
  // agentui names an option by its words and its detail (its Detail is "still in its name, for a
  // screen reader"), not its group, which is the heading over it.
  await app.waitFor("role:option[Large · Not in this plan]");
  expect(app.enabled("role:option[Large · Not in this plan]")).toBe(false);
  expect(app.texts()).toContain("Not in this plan");
  expect(app.accessibility("role:option[Large · Not in this plan]")?.disabled).toBe(true);
});
test("ValueGone retains the stale name and Escape commits nothing", async () => {
  const app = await start();
  await app.press("ValueGone");
  expect(app.shows("label:Model: Previous model, not available")).toBe(true);
  await app.press("id:model-state");
  await app.waitFor("Previous model is not available now. It stays chosen until you pick another.");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("Changes: 0");
});
test("ValueDisabled marks the chosen disabled model unavailable", async () => {
  const app = await start();
  await app.press("ValueDisabled");
  // agentui names a model it marks unavailable by the app's `valueLabel` first (`goneName`),
  // which this fixture always gives.
  await app.waitFor("label:Model: Previous model, not available");
});
test("NoModels distinguishes missing inventory from unmatched search", async () => {
  const app = await start();
  await app.press("NoModels");
  await app.press("id:model-state");
  await app.waitFor("No models yet");
  expect(app.shows("No models found")).toBe(false);
});
test("NoMatch restores results when search is cleared", async () => {
  const app = await start();
  await app.press("id:model-state");
  await app.type("label:Search models", "zzz");
  await app.waitFor("No models found");
  await app.clear("label:Search models");
  // agentui names an option by its words and its detail; this model has none.
  await app.waitFor("role:option[Small]");
});
test("FetchFailed retains models and Retry fires once", async () => {
  const app = await start();
  await app.press("FetchFailed");
  await app.press("id:model-state");
  await app.waitFor("Couldn't fetch the models");
  expect(app.shows("role:alert")).toBe(true);
  await app.press("Retry");
  await app.waitFor("Retries: 1");
  // agentui names an option by its words and its detail; this model has none.
  expect(app.shows("role:option[Small]")).toBe(true);
});
test("LoadingValue preserves its name without calling it unavailable", async () => {
  const app = await start();
  await app.press("LoadingValue");
  await app.waitFor("label:Model: Previous model");
  expect(app.shows("label:Model: Previous model, not available")).toBe(false);
});
test("SourceAndPin shows saving, failure and successful retry", async () => {
  const app = await start();
  await app.press("id:model-state");
  await app.waitFor("Project default");
  await app.press("Pin");
  await app.waitFor("Saving…");
  // agentui's: "Saving…" is a status beside Pin, which is disabled meanwhile (the TSX library
  // renamed the button).
  expect(app.enabled("role:button[Pin]")).toBe(false);
  await app.press("Reject save");
  await app.waitFor("Couldn't save");
  await app.press("Pin");
  await app.waitFor("Saving…");
  await app.press("Complete save");
  await app.waitFor("Unpin");
  expect(app.shows("Couldn't save")).toBe(false);
});
