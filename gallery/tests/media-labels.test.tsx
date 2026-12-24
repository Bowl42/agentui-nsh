// Checks the source overflow thumbnail name and localized viewer, failure and transcript controls.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("Labels combines overflow with its last thumbnail and retains translated media controls", async () => {
  const headless = await isHeadless();
  using app = await open("./fixtures/media-labels.tsx", { platform: "macos", width: 784, height: 1000 });
  for (let i = 1; i <= 3; i++) expect(app.count(`role:button[Screenshot ${i}]`)).toBe(1);
  expect(app.count("role:button[Screenshot 4, 5 additional]")).toBe(1);
  expect(app.count("role:button[Screenshot 5]")).toBe(0);
  if (!headless) await app.waitFor("text:Recording unavailable");
  await app.press("Read transcript");
  expect(app.shows("text:A sample transcript.")).toBe(true);
  await app.press("Screenshot 4, 5 additional");
  await app.waitFor("role:dialog[Screenshot 4]");
  expect(app.texts()).toContain("Picture 4 from 9");
  await app.press("Forward image");
  expect(app.texts()).toContain("Picture 5 from 9");
  await app.press("Dismiss media");
  await app.waitUntil(() => app.count("role:dialog") === 0);
});
