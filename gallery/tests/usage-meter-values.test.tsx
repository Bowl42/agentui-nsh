// Native progressbar is the available read-only numeric range role; nsh has no meter role.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/usage-meter-values.tsx", { platform: "macos", width: 640, height: 700 });
test("Meter names the range and preserves caller value text", async () => {
  const app = await start();
  expect(app.accessibility("id:single")?.role).toBe("progressbar");
  expect(app.accessibility("id:single")?.label).toBe("Context");
  expect(app.accessibility("id:single")?.value).toBe("31% used");
  expect(app.accessibility("id:bar")?.value).toBe("82 of 100");
  expect(app.shows("31%")).toBe(true);
});
test("List provides named ranges across the available row and reset details", async () => {
  const app = await start();
  for (const label of ["Requests this hour", "Tokens today", "Storage"]) {
    expect(app.accessibility(`label:${label}`)?.role).toBe("progressbar");
    expect(app.layout(`label:${label}`)!.width).toBe(288);
  }
  expect(app.accessibility("label:Storage")?.value).toBe("2 of 10 GB");
  expect(app.shows("Resets in 24m")).toBe(true);
});
test("Rings keeps two named ranges in a 16 point graphic", async () => {
  const app = await start();
  expect(app.layout("id:rings:graphic")!.width).toBe(16);
  expect(app.accessibility("label:Weekly")?.value).toBe("41% used");
  expect(app.accessibility("label:5 hours")?.value).toBe("78% used");
  expect(app.shows("label:Ignored")).toBe(false);
});
test("BreakdownPlain opens a bar and plain rows and dismisses", async () => {
  const app = await start();
  await app.press("id:plain");
  await app.waitFor("100 a day");
  expect(app.accessibility("role:progressbar[Plain quota]")?.value).toBe("82 of 100");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("100 a day"));
});
test("RingsBreakdown names both values and returns focus after Escape", async () => {
  const app = await start();
  expect(app.accessibility("id:rings-breakdown")?.label).toBe("Plan limits: Weekly: 41% used, 5 hours: 78% used");
  await app.press("id:rings-breakdown");
  await app.waitFor("Standard");
  expect(app.count("role:progressbar[Weekly]")).toBe(2);
  expect(app.count("role:progressbar[5 hours]")).toBe(2);
  expect(app.texts()).toContain("Resets in 1h 12m");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("Standard"));
  await app.keyboard.press("space");
  await app.waitFor("Standard");
});
