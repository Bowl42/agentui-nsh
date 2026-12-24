// Native drawer source sizes and nested Escape routing are checked independently.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
for (const size of ["tall", "full"] as const)
  test(`phone ${size} drawer reaches sixteen points below the top`, async () => {
    const app = await openPhone("fixtures/drawer-sizes.tsx", { width: 390, height: 844, reducedMotion: true });
    if (!app) return;
    await app.press(`role:button[${size}]`);
    // agentui: as tall as the screen less max(1rem, the status bar): the panel 16pt down, its
    // content under its 1pt border and the 12pt swipe handle (no close button: the TSX library's
    // drawer had one).
    expect(app.layout("id:drawer")!.y).toBe(16 + 1 + 12);
    const cancel = app.layout("role:button[Cancel]")!;
    expect(cancel.y + cancel.height).toBeLessThanOrEqual(844);
    await app.press("role:button[Cancel]");
    expect(app.count("role:dialog[Choose a model]")).toBe(0);
  });
test("short drawer footer puts primary after cancel and remains reachable", async () => {
  const app = await openPhone("fixtures/drawer-sizes.tsx", { width: 844, height: 390, reducedMotion: true });
  if (!app) return;
  await app.press("role:button[default]");
  const primary = app.layout("role:button[Use it]")!,
    cancel = app.layout("role:button[Cancel]")!;
  expect(primary.y).toBe(cancel.y);
  expect(primary.x).toBeGreaterThan(cancel.x);
  expect(primary.y + primary.height).toBeLessThanOrEqual(390);
});
test("nested drawer Escape closes only the child and returns parent focus", async () => {
  const app = await open("fixtures/drawer-sizes.tsx", { platform: "macos", reducedMotion: true });
  await app.press("role:button[full]");
  for (let i = 0; i < 10 && app.viewStyle("role:button[Open nested drawer]")?.opacity !== 0.75; i++)
    await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Open nested drawer]")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.count("role:dialog[Nested drawer]")).toBe(1);
  await app.keyboard.press("escape");
  expect(app.count("role:dialog[Nested drawer]")).toBe(0);
  expect(app.count("role:dialog[Choose a model]")).toBe(1);
  expect(app.viewStyle("role:button[Open nested drawer]")?.opacity).toBe(0.75);
});

for (const colorScheme of ["light", "dark"] as const)
  test(`full drawer keeps its top inset and footer in ${colorScheme}`, async () => {
    const app = await open("fixtures/drawer-sizes.tsx", {
      platform: "macos",
      width: 800,
      height: 640,
      reducedMotion: true,
      colorScheme,
    });
    await app.press("role:button[full]");
    // agentui: 1rem below the window's top, its content under its 1pt border and the 12pt swipe
    // handle (no close button: the TSX library's drawer had one).
    expect(app.layout("id:drawer")!.y).toBe(16 + 1 + 12);
    expect(app.layout("role:button[Cancel]")!.y + app.layout("role:button[Cancel]")!.height).toBeLessThanOrEqual(624);
    try {
      await app.screenshot(`out/ui-round-drawer-${colorScheme}.png`);
    } catch (error) {
      if (!String(error).includes("a screenshot needs a real platform")) throw error;
    }
  });

test("drawer swipe handle is thirty-six by five points", async () => {
  const app = await open("fixtures/drawer-sizes.tsx", { platform: "macos", reducedMotion: true });
  await app.press("role:button[full]");
  // agentui's DrawerSwipeHandle bar (`showSwipeHandle`), 7pt down its 12pt handle; hidden from
  // screen readers in agentui, nsh-base's adjustable grabber here.
  const handle = app.layout("role:adjustable")!;
  expect(handle.y).toBe(16 + 1 + 7);
  expect(handle.width).toBe(36);
  expect(handle.height).toBe(5);
});
