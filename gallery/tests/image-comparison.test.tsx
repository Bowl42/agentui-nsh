// Source Default, ControlledAndLabels and DifferentShapes interaction contracts.
import { test, open, expect } from "nsh/test";
test("ImageComparison Default: keys clamp and pointer movement updates the divider", async () => {
  const app = await open("./fixtures/image-comparison.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("home");
  await app.keyboard.press("right");
  expect(app.shows("text:Requested position: 5")).toBe(true);
  await app.keyboard.press("end");
  await app.keyboard.press("right");
  expect(app.shows("text:Requested position: 100")).toBe(true);
  await app.drag("role:adjustable[Before and after]", { x: -80, y: 0 });
  const clip = app.layout("id:comparison-clip")!,
    stage = app.layout("id:comparison-stage")!;
  expect(clip.width < stage.width).toBe(true);
});
test("ImageComparison ControlledAndLabels: requests do not override the caller position", async () => {
  const app = await open("./fixtures/image-comparison.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("role:button[Controlled labels]");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.shows("text:Requested position: 35")).toBe(true);
  expect(app.shows("text:Original")).toBe(true);
  const clip = app.layout("id:comparison-clip")!,
    stage = app.layout("id:comparison-stage")!;
  expect(Math.abs(clip.width / stage.width - 0.3) < 0.01).toBe(true);
});
