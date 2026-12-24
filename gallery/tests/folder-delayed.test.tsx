// Deferred caller data exercises completion after loading and phone keyboard focus transfer.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headless = await isHeadless();
const headlessTest = headless ? test : test.skip;
const nativeTest = headless ? test.skip : test;
const fixture = "./fixtures/folder-columns.tsx";
test("FolderPicker TypePathUnloaded: a pending parent loads once then completes the typed suffix", async () => {
  using app = await open(fixture, { width: 1100, height: 850, platform: "macos", clock: {} });
  await app.press("role:button[Delayed loading]");
  await app.press("role:button[Choose folder]");
  await app.type("id:folder-path", "");
  await app.keyboard.press("mod+a");
  await app.type("id:folder-path", "~/code/samples/");
  expect(app.accessibility("role:listbox[samples]")!.busy).toBe(true);
  await app.keyboard.press("e");
  expect(app.value("id:folder-path")).toBe("~/code/samples/e");
  expect(app.count("role:option[examples]")).toBe(0);
  await app.wait(1600);
  expect(app.value("id:folder-path")).toBe("~/code/samples/examples");
  expect(app.accessibility("role:option[examples]")!.selected).toBe(true);
  expect(app.texts()).toContain("1 of 1 items");
});
test("FolderPicker keeps typing past a slash while the parent loads", async () => {
  using app = await open(fixture, { width: 1100, height: 850, platform: "macos", clock: {} });
  await app.press("role:button[Delayed loading]");
  await app.press("role:button[Choose folder]");
  await app.type("id:folder-path", "");
  await app.keyboard.press("mod+a");
  await app.type("id:folder-path", "~/code/samples/ex");
  expect(app.accessibility("role:listbox[samples]")!.busy).toBe(true);
  expect(app.value("id:folder-path")).toBe("~/code/samples/ex");
  await app.keyboard.press("a");
  expect(app.value("id:folder-path")).toBe("~/code/samples/exa");
  await app.wait(1600);
  expect(app.value("id:folder-path")).toBe("~/code/samples/examples");
});
nativeTest("FolderPicker preserves the caret after Backspace inside a path ending in a slash", async () => {
  using app = await open(fixture, { width: 1100, height: 850, platform: "macos", clock: {} });
  await app.press("role:button[Choose folder]");
  await app.type("id:folder-path", "");
  await app.keyboard.press("mod+a");
  await app.type("id:folder-path", "~/code/samples/");
  await app.keyboard.press("left");
  await app.keyboard.press("left");
  await app.keyboard.press("backspace");
  expect(app.value("id:folder-path")).toBe("~/code/sampls/");
  await app.keyboard.press("e");
  expect(app.value("id:folder-path")).toBe("~/code/samples/");
});
headlessTest("FolderPicker PhoneLoading: loaded children receive keyboard focus and Backspace restores the parent", async () => {
  using app = await open(fixture, { width: 390, height: 844, platform: "ios", clock: {} });
  await app.press("role:button[Delayed loading]");
  await app.press("role:button[Choose folder]");
  await app.press("role:option[code]");
  await app.keyboard.press("end");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Loading…");
  await app.wait(1600);
  expect(app.count("role:option[examples]")).toBe(1);
  await app.keyboard.press("backspace");
  expect(app.count("role:listbox[code]")).toBe(1);
  await app.keyboard.press("enter");
  expect(app.count("role:listbox[samples]")).toBe(1);
});
