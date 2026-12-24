// Real iOS shell smoke: device geometry and input, without synthetic viewport/module overrides.
// Copy to a temporary .test.tsx beside this file and run through scripts/native.sh.
import { test, open, expect } from "nsh/test";
test("Phone shell routes a conversation then opens and dismisses its browser pane", async () => {
  const app = await open("fixtures/shell-phone-flow.tsx");
  await app.press("id:app-header >> role:button[Toggle Sidebar]");
  await app.waitFor("role:link[A quick question · Unread]");
  await app.press("role:link[A quick question · Unread]");
  await app.waitFor("id:app-header >> text:A quick question");
  await app.waitUntil(() => app.count("role:dialog") === 0);
  await app.press("role:button[Browser]");
  await app.waitFor("role:tab[Files]");
  expect(app.count("role:button[Close panel]")).toBe(1);
  expect(app.shows("app.ts")).toBe(true);
  await app.press("role:button[Close panel]");
  await app.waitUntil(() => app.count("role:tab[Files]") === 0);
  expect(app.shows("id:app-header >> text:A quick question")).toBe(true);
  for (const scheme of ["light", "dark"] as const) {
    await app.setColorScheme(scheme);
    await app.screenshot(`out/shell9-ios-${scheme}.png`);
  }
});

test("Phone shell clears the real safe area and keeps composer tools above the software keyboard", async () => {
  const app = await open("fixtures/shell-safe-insets.tsx");
  const metrics = () => JSON.parse(app.accessibility("id:phone-metrics")!.label!);
  await app.waitUntil(() => metrics().safe.top > 0);
  expect(app.layout("id:app-header")!.y).toBeGreaterThanOrEqual(metrics().safe.top);
  await app.screenshot("out/shell-safe-ios-idle.png");
  await app.type("id:composer:editor", "Example message");
  await app.waitUntil(() => metrics().keyboard.height > 0, { timeout: 10000 });
  const keyboardTop = metrics().window.height - metrics().keyboard.height;
  const frame = app.layout("id:composer:frame")!;
  const send = app.layout("role:button[Send]")!;
  expect(frame.y + frame.height).toBeLessThanOrEqual(keyboardTop);
  expect(send.y + send.height).toBeLessThanOrEqual(keyboardTop);
  await app.screenshot("out/shell-safe-ios-keyboard.png");
  await app.press("text:Dismiss keyboard");
  await app.waitUntil(() => metrics().keyboard.height === 0);
  const dock = app.layout("id:app-dock")!;
  expect(dock.y + dock.height).toBeLessThanOrEqual(metrics().window.height - metrics().safe.bottom);
});

test("Phone sidebar clears the real status bar and shows named areas", async () => {
  const app = await open("fixtures/shell-safe-insets.tsx");
  const metrics = () => JSON.parse(app.accessibility("id:phone-metrics")!.label!);
  await app.press("id:app-header >> role:button[Toggle Sidebar]");
  await app.waitFor("id:sidebar-safe-heading");
  expect(app.layout("id:sidebar-safe-heading")!.y).toBeGreaterThanOrEqual(metrics().safe.top);
  const areas = "role:navigation[Areas]";
  for (const label of ["Chat", "Files", "Settings"]) {
    expect(app.count(`${areas} >> text:${label}`)).toBe(1);
    const row = app.layout(`${areas} >> role:button[${label}]`)!;
    expect(row.height).toBeGreaterThanOrEqual(48);
    expect(row.y + row.height).toBeLessThanOrEqual(metrics().window.height - metrics().safe.bottom);
  }
  for (const scheme of ["light", "dark"] as const) {
    await app.setColorScheme(scheme);
    await app.screenshot(`out/shell-safe-sidebar-${scheme}.png`);
  }
});
