// Pins source acceptance through keyboard activation and the proposal fold action.
import { test, expect, open } from "nsh/test";
test("Accept restores keyboard activation to the decided plan row", async () => {
  using app = await open("./fixtures/plan-keyboard.tsx", { platform: "macos", width: 700, height: 700 });
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Accepts 1");
  expect(app.count("role:region")).toBe(0);
  expect(app.texts()).toContain("Implemented · 12:04");
  await app.keyboard.press("space");
  expect(app.accessibility("role:button[Proposed plan]")?.expanded).toBe(true);
  expect(app.texts()).toContain("Replace the shared helpers and verify their callers.");
  expect(app.count("role:button[Implement]")).toBe(0);
});
test("Proposed expands its Markdown above the ordered decision actions", async () => {
  using app = await open("./fixtures/plan-stories.tsx", { platform: "macos", width: 700, height: 1000 });
  expect(app.count("role:region[Proposed plan]")).toBe(1);
  expect(app.accessibility("role:header[Update the acme helpers]")?.level).toBe(4);
  expect(app.accessibility("role:button[Show all]")?.expanded).toBe(false);
  await app.press("Show all");
  expect(app.accessibility("role:button[Show less]")?.expanded).toBe(true);
  const revise = app.layout("role:button[Revise]")!,
    accept = app.layout("role:button[Implement]")!;
  expect(accept.x).toBeGreaterThan(revise.x);
});
