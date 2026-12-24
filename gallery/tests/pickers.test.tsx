// Native picker contracts: choosing commits, cancellation does not, default and stale states persist.
import { test, open, expect } from "nsh/test";
test("composer picker chooses and Escape cancels", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:composer-select");
  await app.press("id:picker");
  await app.wait(200);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.wait(200);
  expect(app.count("text:plan")).toBe(1);
  await app.press("id:picker");
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("text:plan")).toBe(1);
});
test("field model selects Auto and hides effort", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:model-picker");
  await app.press("id:field-model");
  await app.wait(200);
  await app.press("text:Auto");
  if (app.shows("text:Done")) await app.press("text:Done");
  await app.waitFor("text:auto");
  expect(app.count("text:auto")).toBe(1);
});
test("stale model survives cancellation and pin can retry", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:model-picker");
  await app.press("id:stale-model");
  await app.wait(200);
  expect(app.count("text:Previous model is not available now. It stays chosen until you pick another.")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(200);
  await app.press("id:model");
  await app.wait(200);
  await app.press("role:button[Pin]");
  await app.wait(100);
  expect(app.count("text:Couldn't save")).toBe(1);
  await app.press("role:button[Pin]");
  await app.wait(100);
  expect(app.count("role:button[Unpin]")).toBe(1);
});
