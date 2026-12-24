// Composition must preserve the meter ranges rather than turn them into badge text.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/usage-meter-composition.tsx", { platform: "macos", width: 800, height: 500 });
test("QuotaChip retains the named meter and caller value text", async () => {
  const app = await start();
  expect(app.accessibility("role:progressbar[Requests today]")?.value).toBe("82 of 100");
  expect(app.accessibility("role:progressbar[Storage]")?.value).toBe("4.5 of 10 GB");
});
test("RingsInComposer retains both ranges in the compact toolbar graphic", async () => {
  const app = await start();
  expect(app.accessibility("id:limits")?.label).toBe("Plan limits: Week: 41%, 5 hours: 78%");
  expect(app.layout("id:limits:graphic")!.height).toBe(16);
  await app.press("id:limits");
  expect(app.count("role:progressbar[Week]")).toBe(1);
  expect(app.count("role:progressbar[5 hours]")).toBe(1);
});
