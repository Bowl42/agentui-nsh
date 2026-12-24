// Ensures the composer gallery uses the shared picker controls and their data state.
import { test, open, expect } from "nsh/test";
test("mode picker exposes real effort footer and option button toggles", async () => {
  const app = await open("./fixtures/composer-tools.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("Plan");
  expect(app.texts()).toContain("Edit");
  await app.press("label:Permissions: Ask first");
  expect(app.shows("label:Thinking: Low, the default")).toBe(true);
  expect(app.texts()).toContain("Thinking");
  await app.press("Read only");
  expect(app.texts()).toContain("Read only");
});
