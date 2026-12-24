// Source TouchTablet uses a full touch page even when the viewport is wide.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("TouchTablet covers the window and opens without focusing search", async () => {
  const app = await open("./fixtures/model-picker-scopes.tsx", { platform: "ios", width: 820, height: 1180 });
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  const page = app.layout("id:model-picker:popup:content")!;
  expect(page.x).toBe(0);
  expect(page.y).toBe(0);
  expect(page.width).toBe(820);
  expect(page.height).toBe(1180);
  await app.keyboard.press("x");
  expect(app.value("label:Search models")).toBe("");
  await app.press("Cancel");
  expect(app.shows("label:Search models")).toBe(false);
});
