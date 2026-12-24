// Covers source decided, denied, notice and custom-collapse request scenarios.
import { expect, open, test } from "nsh/test";
// On macOS: agentui's decided row is 28pt under a fine pointer (its Decided story) and 40pt under a finger.
const start = () => open("./fixtures/request-stories.tsx", { platform: "macos", width: 700, height: 800 });
test("Decided starts as a 28pt summary and reveals command without actions", async () => {
  using app = await start();
  const row = "id:allowed:decision";
  expect(app.accessibility(row)?.name).toBe("Allowed echo acme Once · by you");
  expect(app.accessibility(row)?.expanded).toBe(false);
  expect(app.layout(row)!.height).toBe(28);
  expect(app.shows("role:group[Allow the sample command?]")).toBe(false);
  await app.press(row);
  expect(app.shows("role:group[Allow the sample command?]")).toBe(true);
  expect(app.texts()).toContain("echo acme");
  expect(app.shows("Allow once")).toBe(false);
  expect(app.shows("Deny")).toBe(false);
});
test("Denied reopens the original command from its named summary", async () => {
  using app = await start();
  expect(app.accessibility("id:denied:decision")?.name).toBe("Denied acme check By you");
  expect(app.accessibility("id:denied:decision")?.expanded).toBe(false);
  await app.press("id:denied:decision");
  expect(app.texts()).toContain("acme check");
  expect(app.shows("role:group[Allow the sample check?]")).toBe(true);
});
test("Notice has no toggle and places the error before its action", async () => {
  using app = await start();
  expect(app.shows("id:notice:collapse")).toBe(false);
  const error = app.layout("id:notice >> role:alert")!;
  expect(app.texts()).toContain("Could not reach the server.");
  expect(error.y + error.height).toBeLessThanOrEqual(app.layout("role:button[Sign in]")!.y);
});
test("CollapseLabels names both directions of the same disclosure", async () => {
  using app = await start();
  await app.press("Fold request");
  expect(app.accessibility("id:labels:collapse")?.name).toBe("Open request");
  await app.press("Open request");
  expect(app.accessibility("id:labels:collapse")?.name).toBe("Fold request");
});
