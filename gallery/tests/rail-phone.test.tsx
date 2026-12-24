// Phone-idiom rail plays; these assertions do not claim verification on an iOS device.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
const shell = () => open("./fixtures/rail-stories.tsx", { platform: "ios", width: 390, height: 844 });
phoneTest("Rail Phone routes from one sheet menu into a plain sidebar", async () => {
  const app = await shell();
  expect(app.count("role:navigation[Areas]")).toBe(0);
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count("role:navigation[Areas]")).toBe(1);
  expect(app.count("role:link[Files]")).toBe(1);
  await app.press("role:link[Files]");
  expect(app.count("role:dialog")).toBe(0);
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count("role:button[All files]")).toBe(1);
  expect(app.count("role:navigation[Areas]")).toBe(1);
});
phoneTest("Rail PhoneToggle keeps its sheet open until an area is chosen", async () => {
  const app = await shell();
  await app.press("role:button[Toggle Sidebar]");
  await app.press("role:button[Dark theme]");
  expect(String(app.accessibility("role:button[Dark theme]")?.pressed)).toBe("true");
  expect(app.count("role:dialog")).toBe(1);
  await app.press("role:button[Dark theme]");
  expect(String(app.accessibility("role:button[Dark theme]")?.pressed)).toBe("false");
  expect(app.count("role:dialog")).toBe(1);
  await app.press("role:link[Files]");
  expect(app.count("role:dialog")).toBe(0);
});
phoneTest("PhoneSidebarEscape opens from the keyboard and dismisses with one Escape twice", async () => {
  const app = await open("fixtures/sidebar-sheet-keyboard.tsx", { platform: "ios", width: 390, height: 844 });
  for (let i = 0; i < 2; i++) {
    await app.press("role:button[Focus sidebar toggle]");
    await app.keyboard.press("enter");
    expect(app.count("role:dialog")).toBe(1);
    expect(app.count("role:tooltip")).toBe(0);
    await app.keyboard.press("escape");
    expect(app.count("role:dialog")).toBe(0);
  }
});
