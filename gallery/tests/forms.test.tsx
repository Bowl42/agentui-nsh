import { test, open, expect } from "nsh/test";

test("checkbox and switch report their controlled values", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  for (const name of ["checkbox", "switch"]) {
    await app.press(`id:page:${name}`);
    await app.press(`id:${name === "checkbox" ? "check" : "switch"}`);
    expect(app.texts()).toContain("Checked: true");
  }
});

test("textarea does not submit while composing", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:textarea");
  await app.compose("id:composer", "ni");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Submits: 0");
  await app.compose("id:composer", "");
  await app.type("id:composer", "Hello");
  await app.submit("id:composer");
  expect(app.texts()).toContain("Submits: 1");
});

test("Shift Return inserts a line break without submitting", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:textarea");
  await app.type("id:composer", "Hello");
  await app.keyboard.press("shift+enter");
  expect(app.texts()).toContain("Submits: 0");
  expect(app.texts()).toContain("Characters: 6");
});

test("form pages mount and selection controls update", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  for (const name of [
    "separator",
    "label",
    "kbd",
    "input",
    "textarea",
    "field",
    "checkbox",
    "switch",
    "select",
    "native-select",
    "combobox",
    "slider",
    "input-otp",
    "toggle",
    "toggle-group",
    "button-group",
    "input-group",
    "radio-group",
  ]) {
    await app.press(`id:page:${name}`);
  }
  await app.press("id:radio-pro");
  expect(app.texts()).toContain("Selected: pro");
  await app.press("id:page:toggle");
  await app.press("id:toggle");
  expect(app.texts()).toContain("Pressed: true");
  await app.press("id:page:select");
  await app.press("id:select");
  await app.press("text:example.com");
  expect(app.texts()).toContain("example.com");
  await app.press("id:page:combobox");
  await app.type("id:combo-input", "ac");
  await app.press("text:acme");
  expect(app.texts()).toContain("Selected: acme");
});

test("OTP completes a six-digit input", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:input-otp");
  await app.type("id:otp", "12ab3456");
  expect(app.texts()).toContain("Complete: 123456");
});
