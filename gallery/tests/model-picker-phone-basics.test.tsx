// Earlier phone stories follow the newer touch-page transaction: selection commits on Done.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("Phone navigates group cards and dismisses its full page with Done", async () => {
  const app = await open("./fixtures/model-picker-recent.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  await app.press("label:Other");
  await app.waitFor("role:option[Other model]");
  expect(app.shows("Done")).toBe(true);
  await app.press("Done");
  await app.waitUntil(() => !app.shows("label:Search models"));
  expect(app.shows("Chosen: large")).toBe(true);
});
headlessTest("OneGroupPhone opens its four models directly and stages selection until Done", async () => {
  const app = await open("./fixtures/model-picker-navigation.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  expect(app.count("role:option")).toBe(4);
  expect(app.count("role:tab")).toBe(0);
  await app.press("role:option[Beta lite · 100k]");
  expect(app.shows("text:model:beta-lite")).toBe(false);
  await app.press("Done");
  await app.waitFor("text:model:beta-lite");
});
