import { test, open, expect } from "nsh/test";
test("Direction Menu opens to the left and returns focus with Right", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  expect(app.count("role:menuitem[Move to]")).toBe(1);
  await app.keyboard.press("right");
  expect(app.count("role:menuitem[Research]")).toBe(0);
  await app.keyboard.press("left");
  await app.wait(200);
  expect(app.count("role:menuitem[Research]")).toBe(1);
  const research = app.layout("role:menuitem[Research]")!;
  expect(app.viewStyle("role:menuitem[Research]")?.opacity).toBe(0.75);
  expect(research.x + research.width).toBeLessThanOrEqual(app.layout("role:menuitem[Move to]")!.x + 8);
  await app.keyboard.press("right");
  await app.wait(200);
  expect(app.count("role:menuitem[Research]")).toBe(0);
  await app.keyboard.press("left");
  expect(app.count("role:menuitem[Research]")).toBe(1);
  await app.keyboard.press("escape");
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:menu")).toBe(0);
  expect(app.viewStyle("role:button[Chat actions]")?.opacity).toBe(0.75);
});

test("Direction Menu activates the first submenu item with Enter", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  for (const key of ["tab", "down", "down", "left", "enter"]) await app.keyboard.press(key);
  await app.wait(200);
  expect(app.texts()).toContain("Moved to Research");
  expect(app.count("role:menu")).toBe(0);
});

test("Direction Menu opens on hover and closes both menus on selection", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  await app.press("role:button[Chat actions]");
  await app.hover("role:menuitem[Move to]");
  await app.wait(200);
  await app.hover("role:menuitem[Research]");
  await app.wait(550);
  expect(app.count("role:menuitem[Research]")).toBe(1);
  await app.press("role:menuitem[Research]");
  await app.wait(200);
  expect(app.texts()).toContain("Moved to Research");
  expect(app.count("role:menu")).toBe(0);
});

for (const key of ["enter", "left"]) {
  test(`Direction Menu focuses a single context child with ${key} and dismisses both levels`, async () => {
    const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
    await app.rightClick("id:context");
    await app.keyboard.press("down");
    await app.keyboard.press(key);
    await app.wait(200);
    expect(app.viewStyle("role:menuitem[Inbox]")?.opacity).toBe(0.75);
    await app.keyboard.press("enter");
    await app.wait(200);
    expect(app.texts()).toContain("Sent");
    expect(app.count("role:menu")).toBe(0);
  });
}

for (const [key, target] of [["down", "Delete"], ["up", "Rename"]]) {
  test(`Direction Menu ${key} moves past the closed submenu`, async () => {
    const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
    for (const k of ["tab", "down", "down", "left", "right"]) await app.keyboard.press(k);
    await app.wait(250);
    await app.keyboard.press(key);
    await app.wait(200);
    expect(app.count("role:menuitem[Research]")).toBe(0);
    expect(app.viewStyle(`role:menuitem[${target}]`)?.opacity).toBe(0.75);
  });
}

for (const tab of ["tab", "shift+tab"]) {
  test(`Direction Menu ${tab} dismisses both levels`, async () => {
    const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
    for (const key of ["tab", "down", "down", "left", tab]) await app.keyboard.press(key);
    await app.wait(200);
    expect(app.count("role:menu")).toBe(0);
  });
}

test("Direction Menu moving focus past a hovered trigger closes its submenu", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  await app.press("role:button[Chat actions]");
  await app.hover("role:menuitem[Move to]");
  await app.wait(200);
  expect(app.count("role:menuitem[Research]")).toBe(1);
  await app.keyboard.press("down");
  await app.wait(200);
  expect(app.count("role:menuitem[Research]")).toBe(0);
  expect(app.viewStyle("role:menuitem[Delete]")?.opacity).toBe(0.75);
});

test("Direction Menu hovering a sibling dismisses the submenu", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  for (const key of ["tab", "down", "down", "left"]) await app.keyboard.press(key);
  await app.hover("role:menuitem[Delete]");
  await app.wait(550);
  expect(app.count("role:menuitem[Research]")).toBe(0);
  expect(app.count("role:menuitem[Delete]")).toBe(1);
});

test("Direction Menu pressing a context child closes its parent", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  await app.rightClick("id:context");
  await app.press("role:menuitem[Send to]");
  await app.wait(200);
  await app.press("role:menuitem[Inbox]");
  await app.wait(200);
  expect(app.texts()).toContain("Sent");
  expect(app.count("role:menu")).toBe(0);
});

for (const [trigger, child] of [
  ["Panels", "menuitemcheckbox[Sidebar]"],
  ["Layout", "menuitemradio[List]"],
]) {
  test(`RTL Menubar focuses ${child} as the only enabled submenu item`, async () => {
    const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
    await app.press("id:view-menu");
    await app.hover(`role:menuitem[${trigger}]`);
    await app.waitFor(`role:${child}`);
    await app.keyboard.press("left");
    await app.wait(200);
    expect(app.viewStyle(`role:${child}`)?.opacity).toBe(0.75);
  });
}

test("RTL submenu drops card hover when dismissed beneath the pointer", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  await app.press("role:button[Chat actions]");
  await app.hover("role:menuitem[Move to]");
  await app.wait(200);
  await app.hover("role:menuitem[Research]");
  await app.keyboard.press("right");
  await app.wait(200);
  expect(app.count("role:menuitem[Research]")).toBe(0);
  await app.hover("role:menuitem[Move to]");
  await app.wait(200);
  expect(app.count("role:menuitem[Research]")).toBe(1);
  await app.hover("role:button[Chat actions]");
  await app.wait(550);
  expect(app.count("role:menuitem[Research]")).toBe(0);
  expect(app.count("role:menuitem[Move to]")).toBe(1);
});

test("RTL submenu skips radio items disabled by their group", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  await app.press("role:button[Sort]");
  await app.keyboard.press("down");
  await app.keyboard.press("left");
  await app.wait(200);
  expect(app.enabled("role:menuitemradio[Size]")).toBe(false);
  expect(app.viewStyle("role:menuitem[Name]")?.opacity).toBe(0.75);
});

test("RTL submenu exposes expanded state on its menu item", async () => {
  const app = await open("fixtures/direction-menu.tsx", { platform: "macos" });
  for (const key of ["tab", "down", "down"]) await app.keyboard.press(key);
  const trigger = "role:menuitem[Move to]";
  expect(app.accessibility(trigger)?.expanded).toBe(false);
  await app.keyboard.press("left");
  expect(app.accessibility(trigger)?.expanded).toBe(true);
  await app.keyboard.press("right");
  expect(app.accessibility(trigger)?.expanded).toBe(false);
});
