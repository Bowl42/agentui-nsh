// Phone field Auto stays above the group cards and follows Done/Cancel staging.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("Phone keeps Auto above its groups and commits only with Done", async () => {
  const app = await open("./fixtures/model-picker-field-layout.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("id:field");
  await app.waitFor("id:model-picker:auto");
  const auto = app.layout("id:model-picker:auto")!,
    group = app.layout("label:Acme")!;
  expect(auto.y + auto.height <= group.y).toBe(true);
  await app.press("label:Acme");
  await app.press("Small");
  await app.press("Done");
  await app.waitFor("Value: small");
  await app.press("id:field");
  await app.press("id:model-picker:auto");
  expect(app.shows("Value: small")).toBe(true);
  await app.press("Done");
  await app.waitFor("Value: auto");
});
