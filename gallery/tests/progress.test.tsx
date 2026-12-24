// Checks native display wrappers against agentui interaction and accessibility behavior.
import { expect, open, test } from "nsh/test";
test("progress value follows controlled changes", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:progress");
  await app.press("id:progress:decrease");
  expect(app.texts()).toContain("40%");
  expect(app.accessibility()?.children.find((node) => node.name === "Context used")?.role).toBe("progressbar");
  await app.press("id:progress:increase");
  await app.press("id:progress:increase");
  expect(app.texts()).toContain("60%");
});
