// Keyboard traversal, native menu selection, and app-owned navigation.
import { test, open, expect } from "nsh/test";

test("in-window menubar selects and traverses menus with the keyboard", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:menubar");
  await app.press("id:menubar-file");
  expect(app.enabled("role:menuitem[Unavailable]")).toBe(false);
  await app.press("text:Copy");
  expect(app.count("text:Copied")).toBe(1);
  await app.press("id:menubar-file");
  await app.keyboard.press("escape");
  await app.wait(200);
  await app.keyboard.press("right");
  await app.keyboard.press("enter");
  expect(app.count("text:Show details")).toBe(1);
  await app.press("text:Show details");
  expect(app.accessibility("role:menuitemcheckbox[Show details]")?.checked).toBe("true");
  await app.keyboard.press("escape");
});

for (const action of ["hover", "right"]) {
  test(`open menubar switches directly from File to View on ${action}`, async () => {
    const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
    await app.press("id:page:menubar");
    await app.press("id:menubar-file");
    await app.waitFor("role:menuitem[Unavailable]");
    if (action === "hover") await app.hover("id:menubar-view");
    else await app.keyboard.press("right");
    await app.waitFor("role:menuitemcheckbox[Show details]");
    expect(app.count("role:menuitem[Unavailable]")).toBe(0);
    await app.keyboard.press("right");
    await app.waitFor("role:menuitem[Unavailable]");
    expect(app.count("role:menuitemcheckbox[Show details]")).toBe(0);
    await app.keyboard.press("escape");
    expect(app.count("role:menuitem[Unavailable]")).toBe(0);
  });
}

test("navigation panels support Escape, arrow traversal and link selection", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:navigation-menu");
  expect(app.count("role:navigation[Docs]")).toBe(1);
  await app.press("id:navigation:start");
  expect(app.count("role:link[Introduction]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:link[Introduction]")).toBe(0);
  await app.keyboard.press("right");
  await app.keyboard.press("enter");
  expect(app.count("role:link[Runs]")).toBe(1);
  expect(app.enabled("id:navigation-link:unavailable")).toBe(false);
  await app.keyboard.press("enter");
  await app.wait(200);
  expect(app.count("text:#runs")).toBe(1);
  expect(app.count("role:link[Runs]")).toBe(0);
  await app.press("id:navigation:docs");
  expect(app.count("text:#docs")).toBe(1);
  expect(app.openedUrls()).toEqual([]);
});
