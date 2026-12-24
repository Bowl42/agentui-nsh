// Port Alert Basic role count and both TwoActions source geometry assertions.
import { test, open, expect } from "nsh/test";
test("basic alerts expose three alert roles with title and description combinations", async () => {
  const app = await open("fixtures/alert-stories.tsx", { platform: "macos" });
  expect(app.count("role:alert")).toBe(3);
  expect(app.texts()).toContain("Your changes have been saved.");
  expect(app.texts()).toContain("An alert with a title and a description.");
  expect(app.texts()).toContain("Description only.");
});
test("wide alert actions clear both text rows and align with the title", async () => {
  const app = await open("fixtures/alert-stories.tsx", { platform: "macos" });
  const action = app.layout("id:discard-wide")!,
    title = app.layout("text:Wide unsaved changes")!,
    description = app.layout("text:Wide edits are not saved yet.")!;
  expect(title.x + title.width).toBeLessThanOrEqual(action.x);
  expect(description.x + description.width).toBeLessThanOrEqual(action.x);
  expect(action.y).toBeLessThan(title.y + title.height);
  await app.press("id:discard-wide");
  expect(app.texts()).toContain("Discarded: 1");
});
test("narrow alert actions stack below description and remain at the trailing inset", async () => {
  const app = await open("fixtures/alert-stories.tsx", { platform: "macos" });
  const action = app.layout("id:discard-narrow")!,
    title = app.layout("text:Narrow unsaved changes")!,
    description = app.layout("text:Narrow edits are not saved yet.")!,
    alert = app.layout("id:narrow")!;
  expect(description.y).toBeGreaterThanOrEqual(title.y + title.height);
  expect(action.y).toBeGreaterThanOrEqual(description.y + description.height);
  const save = app.layout("id:save-narrow")!;
  expect(app.enabled("id:save-narrow")).toBe(false);
  expect(Math.round(alert.x + alert.width - save.x - save.width)).toBe(13);
  await app.press("id:discard-narrow");
  expect(app.texts()).toContain("Discarded: 1");
});
