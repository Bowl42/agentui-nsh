// Checks native display wrappers against agentui interaction and accessibility behavior.
import { expect, open, test } from "nsh/test";
test("alert action saves", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:alert");
  await app.press("id:alert:save");
  expect(app.texts()).not.toContain("Unsaved changes");
  expect(app.texts()).toContain("Changes saved");
});
