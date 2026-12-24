// Source Narrowing/Crowded/CompactFolds stories: native measurements, never window-width breakpoints.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-toolbar.tsx", { platform: "macos", width: 1024, height: 700 });
test("Narrowing yields hints, labels, then optional tools by composer width", async () => {
  const app = await start();
  await app.waitFor("id:hint");
  expect(app.shows("id:permission-label")).toBe(true);
  await app.press("560");
  await app.waitFor("id:hint", { state: "gone" });
  expect(app.shows("id:permission-label")).toBe(true);
  await app.press("440");
  await app.waitFor("id:permission-label", { state: "gone" });
  expect(app.shows("id:permissions")).toBe(true);
  expect(app.shows("id:effort")).toBe(true);
  expect(app.shows("id:meter")).toBe(true);
  await app.press("360");
  await app.waitFor("label:Options");
  expect(app.shows("id:permissions")).toBe(false);
  expect(app.shows("id:meter")).toBe(false);
  expect(app.shows("id:effort")).toBe(false);
});
test("Crowded folds intrinsic overflow and unfolds when room returns", async () => {
  const app = await start();
  await app.press("Crowded");
  await app.press("440");
  await app.waitFor("label:Options");
  expect(app.shows("id:permissions")).toBe(false);
  expect(app.shows("id:meter")).toBe(false);
  const account = app.layout("id:account")!,
    send = app.layout("id:composer:submit")!;
  expect(account.x + account.width).toBeLessThan(send.x);
  await app.press("880");
  await app.waitFor("id:permissions");
  await app.waitFor("label:Options", { state: "gone" });
  expect(app.shows("id:meter")).toBe(true);
});
test("CompactFoldsWide retains complete tool values without options", async () => {
  const app = await start();
  await app.press("900");
  await app.press("Keep meters");
  await app.waitFor("Pro");
  expect(app.shows("48%")).toBe(true);
  expect(app.shows("id:permission-label")).toBe(true);
  expect(app.shows("label:Options")).toBe(false);
});
test("CompactFoldsPhone retains compact meters and opens the breakdown", async () => {
  const app = await start();
  await app.press("Keep meters");
  await app.press("384");
  await app.waitFor("label:Options");
  await app.waitFor("id:permissions", { state: "gone" });
  expect(app.shows("Pro")).toBe(false);
  expect(app.shows("48%")).toBe(true);
  expect(app.layout("id:endpoint")!.width).toBeLessThan(80);
  const meter = app.layout("id:meter")!,
    send = app.layout("id:composer:submit")!;
  expect(meter.x + meter.width).toBeLessThan(send.x);
  await app.press("id:meter");
  await app.waitFor("Compact now");
});

test("Narrow anchors folded permissions above its own composer", async () => {
  const app = await start();
  await app.press("360");
  await app.waitFor("label:Options");
  expect(app.layout("label:Options")!.height).toBe(28);
  await app.press("label:Options");
  await app.waitFor("role:dialog[Options]");
  await app.press("Ask first");
  await app.waitFor("role:listbox[Permissions]");
  await app.waitUntil(() => {
    const box = app.layout("role:dialog[Permissions]")!,
      frame = app.layout("id:composer:frame")!;
    return Math.abs(box.y + box.height - (frame.y - 8)) <= 1;
  });
  const list = app.layout("role:dialog[Permissions]")!,
    frame = app.layout("id:composer:frame")!;
  // agentui's popup is the list's own surface, 8 points above the composer
  //.
  expect(Math.abs(list.y + list.height - (frame.y - 8))).toBeLessThanOrEqual(1);
  expect(list.x + list.width).toBeGreaterThan(frame.x + frame.width / 2);
});
