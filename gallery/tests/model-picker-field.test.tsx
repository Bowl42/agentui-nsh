// Source field ownership, Auto and reset contracts through native picker controls.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/model-picker-field.tsx", { platform: "macos", width: 640, height: 640 });
test("EffortElsewhere leaves the field trigger naming only the model", async () => {
  const app = await start();
  expect(app.accessibility("id:picker")?.label).toBe("Model: Large");
});
test("EffortHere includes the locally editable thinking step", async () => {
  const app = await start();
  await app.press("Effort here");
  expect(app.accessibility("id:picker")?.label).toBe("Model: Large · High");
});
test("ThinkingReset restores and announces the model default", async () => {
  const app = await start();
  await app.press("Effort here");
  await app.press("id:picker");
  await app.press("Back to the default, Medium");
  expect(app.shows("Reset calls: 1")).toBe(true);
  expect(app.shows("Back to the default, Medium")).toBe(false);
  expect(app.shows("label:Thinking: Medium, the default")).toBe(true);
  await app.keyboard.press("escape");
  await app.waitFor("label:Model: Large · Medium");
});
test("Choose closes the list and shows the new model default", async () => {
  const app = await start();
  await app.press("Effort here");
  await app.press("id:picker");
  await app.press("text:Small");
  await app.waitFor("label:Model: Small · Medium");
  expect(app.shows("role:listbox")).toBe(false);
  expect(app.shows("Chosen: small")).toBe(true);
});
test("OneGroupSearch finds Auto and clears the chosen model", async () => {
  const app = await start();
  await app.press("Search always");
  await app.press("id:picker");
  await app.type("label:Search models", "aut");
  expect(app.count("role:option")).toBe(1);
  await app.keyboard.press("enter");
  await app.waitFor("label:Model: Auto");
  expect(app.shows("Chosen: null")).toBe(true);
});
test("FewModels opens Auto first and arrows into the model list", async () => {
  const app = await start();
  await app.press("Auto");
  await app.press("id:picker");
  expect(app.shows("label:Search models")).toBe(false);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: large");
});
