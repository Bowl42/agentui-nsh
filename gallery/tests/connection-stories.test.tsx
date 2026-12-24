// Source connection empty/loading/failure states through native labels and callbacks.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/connection-stories.tsx", { platform: "macos", width: 640, height: 480 });
test("NoMatch displays caller words after filtering", async () => {
  const app = await start();
  await app.type("label:Filter connections", "zzz");
  await app.waitFor("No connection matches");
  // agentui's row is named by its text (the TSX library's was "acme, Available").
  expect(app.shows("role:button[acme Available]")).toBe(false);
});
test("Loading announces one loading state without an empty message", async () => {
  const app = await start();
  await app.press("Loading");
  await app.waitFor("label:Loading connections…");
  expect(app.count("label:Loading connections…")).toBe(1);
  expect(app.shows("No connections")).toBe(false);
});
test("Failed displays the reason and retries exactly once", async () => {
  const app = await start();
  await app.press("Failed");
  await app.waitFor("Couldn't load the connections");
  await app.press("Retry");
  await app.waitFor("Retries: 1");
  expect(app.shows("No connections")).toBe(false);
});
test("DetailsStates distinguishes none, loading and unavailable", async () => {
  const app = await start();
  await app.press("DetailsStates");
  await app.waitFor("Choose a connection to see its details.");
  expect(app.shows("label:Loading connections…")).toBe(true);
  expect(app.shows("role:alert")).toBe(true);
  expect(app.texts()).toContain("This connection can't be shown.");
  expect(app.texts()).toContain("Unknown · Checked 3 days ago · May be out of date");
  expect(app.texts()).toContain("The last check timed out.");
});
