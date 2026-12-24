// Source stopped footer and answer identity checks use actual native views and rendered ink.
import { expect, open, test } from "nsh/test";
test("FooterStopped reveals complete actions and stopped facts without a bare work title", async () => {
  using app = await open("./fixtures/turn-footer-stopped.tsx", { platform: "macos", width: 800, height: 700 });
  expect(app.shows("id:stopped-footer")).toBe(false);
  await app.press("Stop");
  await app.waitFor("id:stopped-footer");
  for (const label of ["Copy", "Retry", "Branch from here", "More"])
    expect(app.shows(`role:button[${label}]`)).toBe(true);
  expect(app.accessibility("id:stopped-facts")!.name).toContain("Stopped by you");
  expect(app.texts()).toContain("12:06");
  expect(app.layout("id:stopped-copy:icon")!.x).toBe(app.layout("id:alone-answer")!.x);
  expect(app.shows("id:alone:work")).toBe(false);
  expect(app.texts()).toContain("Stopped: 2 mounts");
});
test("EndsInPlace preserves both answer instances when stopped", async () => {
  using app = await open("./fixtures/turn-footer-stopped.tsx", { platform: "macos", width: 800, height: 700 });
  const header = app.layout("id:alone:work")!;
  expect(app.layout("id:alone-answer")!.y - header.y - header.height).toBe(8);
  const step = app.layout("id:step")!;
  expect(app.layout("id:steps-answer")!.y - step.y - step.height).toBe(12);
  await app.press("Stop");
  expect(app.texts()).toContain("Stopped: 2 mounts");
});
