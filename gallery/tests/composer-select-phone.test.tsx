// Touch stories run headless as iOS; native iOS remains explicitly unverified.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
const start = () => openPhone("./fixtures/composer-select-phone.tsx", { width: 390, height: 844 });
test("Phone commits a choice and Done dismisses without another choice", async () => {
  const app = await start();
  if (!app) return;
  await app.press("id:phone-picker");
  await app.waitFor("role:option");
  // agentui's sheet closes by its header's Done.
  const close = app.layout("role:button[Done]")!;
  const first = app.layout("role:option >> nth=0")!;
  expect(first.y >= close.y + close.height).toBe(true);
  await app.press("role:option[Plan]");
  await app.waitFor("Chosen: plan");
  await app.waitUntil(() => app.count("role:option") === 0);
  await app.press("id:phone-picker");
  await app.waitFor("Done");
  await app.press("Done");
  await app.waitUntil(() => app.count("role:option") === 0);
  expect(app.texts()).toContain("Chosen: plan");
});
test("ModePickerLabels uses caller title, trigger and Done words", async () => {
  const app = await start();
  if (!app) return;
  expect(app.shows("label:Access: Ask first")).toBe(true);
  await app.press("id:labels-picker");
  await app.waitFor("label:Access choices");
  await app.press("Finish");
  await app.waitUntil(() => app.count("role:option") === 0);
});
test("PhoneModeFooter stays below the choices and its action retains the sheet", async () => {
  const app = await start();
  if (!app) return;
  await app.press("id:labels-picker");
  await app.waitFor("id:picker-footer");
  const row = app.layout("role:option[Plan]")!;
  const footer = app.layout("id:picker-footer")!;
  expect(footer.y >= row.y + row.height).toBe(true);
  await app.press("Learn more");
  expect(app.texts()).toContain("Learned: 1");
  expect(app.shows("role:option[Plan]")).toBe(true);
});
test("Phone trigger honors class while its controlled sheet stays usable", async () => {
  const app = await start();
  if (!app) return;
  expect(app.shows("id:hidden-picker")).toBe(false);
  await app.press("id:open-hidden");
  await app.waitFor("role:option[Plan]");
  await app.press("role:option[Plan]");
  await app.waitFor("Chosen: plan");
  await app.waitUntil(() => app.count("role:option") === 0);
});
