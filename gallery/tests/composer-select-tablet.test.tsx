// Source TouchTabletModes keeps the native mode sheet at the touch window's width.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("TouchTabletModes spans the wide touch screen and commits a mode", async () => {
  const app = await open("./fixtures/composer-select-tablet.tsx", { platform: "ios", width: 820, height: 1180 });
  await app.press("id:mode");
  await app.waitFor("Autonomous");
  expect(app.layout("role:dialog[Permissions]")!.width).toBe(820);
  await app.press("Autonomous");
  await app.waitFor("text:Chosen autonomous");
  expect(app.shows("role:dialog[Permissions]")).toBe(false);
});
