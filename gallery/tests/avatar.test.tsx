// Checks native display wrappers against agentui interaction and accessibility behavior.
import { expect, open, test } from "nsh/test";
test("avatar has labelled initials and overflow count", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:avatar");
  expect(app.texts()).toContain("SA");
  expect(app.texts()).toContain("+3");
  expect(app.accessibility("role:image[sam, success]")?.name).toBe("sam, success");
});
