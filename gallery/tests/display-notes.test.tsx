// Checks native display wrappers against agentui interaction and accessibility behavior.
import { expect, open, test } from "nsh/test";
test("display labels preserve validation functions and badge hover preserves text opacity", async () => {
  const app = await open("fixtures/display-notes.tsx", { platform: "macos" });
  await app.press("Finish");
  expect(app.shows("text:Required: choice")).toBe(true);
  await app.hover("Neutral badge");
  expect(app.viewStyle("Neutral badge")?.effectiveOpacity).toBe(1);
});
