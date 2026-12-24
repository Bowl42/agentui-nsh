// Source Combobox Default, EmptyAndEscape, WithClear and Disabled interactions.
import { test, open, expect } from "nsh/test";
test("combobox filters and chooses with the keyboard then clears", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:combobox");
  await app.type("id:combo-input", "ac");
  expect(app.count("role:option[acme]")).toBe(1);
  expect(app.count("role:option[example.com]")).toBe(0);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: acme");
  expect(app.value("id:combo-input")).toBe("acme");
  // agentui's ComboboxClear is named "Clear" (the TSX library's "Clear selection").
  await app.press("role:button[Clear]");
  expect(app.value("id:combo-input")).toBe("");
});
test("combobox empty search dismisses on Escape and disabled input refuses edits", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:combobox");
  expect(app.enabled("label:Disabled project")).toBe(false);
  await app.type("id:combo-input", "zzz");
  expect(app.count("text:No results found")).toBe(1);
  await app.keyboard.press("escape");
  expect(app.count("text:No results found")).toBe(0);
});

test("combobox Return chooses the first filtered result", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:combobox");
  await app.type("id:combo-input", "ac");
  await app.keyboard.press("enter");
  expect(app.value("id:combo-input")).toBe("acme");
});

test("combobox disabled options cannot be chosen by pointer or keyboard", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:combobox");
  await app.press("id:combo-input");
  await app.keyboard.press("down");
  expect(app.enabled("role:option[Unavailable]")).toBe(false);
  let refused = false;
  try {
    await app.press("role:option[Unavailable]");
  } catch {
    refused = true;
  }
  expect(refused).toBe(true);
  expect(app.texts()).toContain("Selected: ");
  await app.keyboard.press("up");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Selected: example");
});
