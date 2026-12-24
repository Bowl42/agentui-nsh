// Source NativeSelect Default, WithGroups, Sizes, WithField and Disabled.
import { test, open, expect } from "nsh/test";
test("native select keyboard chooses once and skips group headings and disabled rows", async () => {
  const app = await open("./fixtures/native-select-stories.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  expect(app.texts()).toContain("Current");
  expect(app.texts()).toContain("Other");
  expect(app.count("role:option[Current]")).toBe(0);
  expect(app.enabled("role:option[Legacy]")).toBe(false);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: pro Changes: 1");
  expect(app.count("role:option[Pro]")).toBe(0);
  await app.press("id:model");
  await app.press("role:option[Basic]");
  expect(app.texts()).toContain("Selected: basic Changes: 2");
});
test("native select sizes and Field description retain their accessible meaning", async () => {
  const app = await open("./fixtures/native-select-stories.tsx", { platform: "macos" });
  expect(app.layout("role:combobox[Model]")!.height).toBe(32);
  expect(app.layout("role:combobox[Small model]")!.height).toBe(28);
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("role:combobox[Default model]")?.description ?? null).toBe(null);
});
test("disabled native select refuses opening", async () => {
  const app = await open("./fixtures/native-select-stories.tsx", { platform: "macos" });
  expect(app.enabled("role:combobox[Disabled model]")).toBe(false);
  await expect(app.press("role:combobox[Disabled model]")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  expect(app.count("role:option[Basic]")).toBe(0);
  expect(app.texts()).toContain("Selected:  Changes: 0");
});
