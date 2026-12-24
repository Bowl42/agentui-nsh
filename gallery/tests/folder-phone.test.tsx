// Phone idiom tests exercise flat folder navigation and exact typed-path selection headlessly; iOS hardware is unverified.
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { test, open, expect } from "nsh/test";
import { isHeadless, supportsIos } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size and `modules` fakes (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
const iosTest = (await supportsIos()) ? test : test.skip;
const fixture = "./fixtures/folder-columns.tsx",
  options = { platform: "ios" as const, width: 390, height: 844 };
async function replace(app: Awaited<ReturnType<typeof open>>, text: string) {
  await app.type("id:folder-path", "");
  await app.keyboard.press("mod+a");
  await app.type("id:folder-path", text);
}
headlessTest("FolderPicker PhoneTypedPath: Choose takes the typed folder instead of its parent", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Choose folder]");
  await replace(app, "~/code/");
  expect(app.count("role:option[app]")).toBe(1);
  await app.type("id:folder-path", "app");
  await app.press("role:button[Choose]");
  expect(app.accessibility("id:chosen")!.name).toBe("~/code/app");
});
headlessTest("FolderPicker PhoneTypedNothing: an unknown path never chooses its parent", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Choose folder]");
  await replace(app, "~/code/nothing");
  expect(app.enabled("role:button[Choose]")).toBe(false);
});
headlessTest("FolderPicker FilesDimmedPhone: disabled files stay inert while keyboard traversal skips them", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Dim files]");
  await app.press("role:button[Choose folder]");
  expect(app.accessibility("role:option[readme.txt]")!.disabled).toBe(true);
  await expect(app.press("role:option[readme.txt]")).rejects.toThrow();
  expect(app.value("id:folder-path")).toBe("~");
  await app.press("role:option[Pictures]");
  await app.keyboard.press("left");
  await app.keyboard.press("end");
  await app.keyboard.press("enter");
  expect(app.value("id:folder-path")).toBe("~/pictures");
  expect(app.count("role:option[readme.txt]")).toBe(0);
});
headlessTest("FolderPicker Phone: single-level navigation restores the parent on Backspace", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Choose folder]");
  expect(app.count("role:adjustable")).toBe(0);
  expect(app.count("role:listbox[~]")).toBe(1);
  await app.press("role:option[code]");
  expect(app.count("role:listbox[code]")).toBe(1);
  expect(app.count("role:option[Documents]")).toBe(0);
  expect(app.value("id:folder-path")).toBe("~/code");
  await app.keyboard.press("backspace");
  expect(app.count("role:listbox[~]")).toBe(1);
  await app.keyboard.press("enter");
  expect(app.count("role:listbox[code]")).toBe(1);
});

headlessTest("FolderPicker TypePathPhone: Tab completion filters a level and breadcrumb returns to the root", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[No places]");
  await app.press("role:button[Choose folder]");
  await replace(app, "~/co");
  expect(app.value("id:folder-path")).toBe("~/code");
  await app.keyboard.press("tab");
  expect(app.value("id:folder-path")).toBe("~/code/");
  await app.keyboard.press("a");
  expect(app.value("id:folder-path")).toBe("~/code/app");
  expect(app.texts()).toContain("1 of 2 items");
  await replace(app, "~/code/");
  expect(app.count("role:option[samples]")).toBe(1);
  await app.keyboard.press("z");
  await app.keyboard.press("z");
  expect(app.texts()).toContain("No matches");
  await replace(app, "~/code");
  await app.keyboard.press("enter");
  await app.press("role:button[~]");
  expect(app.value("id:folder-path")).toBe("~");
  expect(app.count("role:option[Pictures]")).toBe(1);
});

headlessTest("FolderPicker TouchPage: keyboard bounds retain header actions and avoid input autofocus", async () => {
  using app = await open(fixture, { ...options, modules: { nsh: { keyboardFrame: { height: 300, duration: 0 } } } });
  await app.press("role:button[Choose folder]");
  const page = app.layout("id:folder-picker-page:content")!;
  expect(page.y).toBe(0);
  expect(page.width).toBe(390);
  expect(page.y + page.height).toBe(544);
  expect(app.count("role:button[Cancel]")).toBe(1);
  expect(app.layout("role:button[Choose]")!.y).toBeLessThan(56);
  await app.keyboard.press("z");
  expect(app.value("id:folder-path")).toBe("~");
  await app.press("role:button[Choose]");
  expect(app.count("role:dialog[Choose a folder]")).toBe(0);
  expect(app.accessibility("id:calls")!.name).toBe("1");
});

iosTest("FolderPicker Phone: Places reset navigation and a controlled choice reopens at its folder", async () => {
  using app = await openPhoneGeometry(fixture, options);
  const { window, safe } = phoneMetrics(app);
  await app.press("role:button[Finish loading]");
  await app.press("role:button[Choose folder]");
  await app.press("role:option[code]");
  expect(app.count("role:button[~]")).toBe(0);
  await app.press("role:combobox[Places]");
  await app.press("role:option[Home]");
  expect(app.count("role:listbox[~]")).toBe(1);
  await app.press("role:option[code]");
  await app.press("role:option[samples]");
  await app.waitFor("role:option[examples]");
  await app.press("role:button[code]");
  await app.press("role:button[Choose]");
  expect(app.accessibility("id:chosen")!.name).toBe("~/code");
  await app.press("role:button[Choose folder]");
  expect(app.count("role:listbox[code]")).toBe(1);
  await app.press("role:combobox[Places]");
  await app.press("role:option[Recent]");
  // agentui: the place's folder by `pathOf`, its id by default (folder-columns' Places test).
  expect(app.value("id:folder-path")).toBe("recent");
  expect(app.count("role:button[Columns]")).toBe(0);
  expect(app.count("role:button[Sort by Name]")).toBe(0);
  const bounds = app.layout("id:folder-picker-page:content")!;
  expect(bounds.width).toBe(window.width - safe.left - safe.right);
  expect(bounds.height).toBe(window.height - safe.top - safe.bottom);
});
