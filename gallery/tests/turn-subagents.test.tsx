// Ports subagent source plays through native disclosure, geometry and accessibility state.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const start = () => open("fixtures/turn-subagents.tsx", { platform: "macos", width: 700, height: 1000 });
test("SubagentsRunning aligns named progress with each live title", async () => {
  const headless = await isHeadless();
  using app = await start();
  expect(app.texts()).toContain("3 steps");
  expect(app.texts()).toContain("Starting");
  expect(app.accessibility("id:build")?.description).toBe("Reading scripts/images.ts");
  expect(app.layout("id:build:progress")!.x).toBe(app.layout("id:build:title")!.x);
  expect(app.count("id:build >> role:progressbar")).toBe(1);
  expect(app.count("id:build:run")).toBe(0);
  if (!headless) {
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/turn-subagents-${scheme}.png`);
    }
  }
});
test("SubagentsOpened lists nested work without a duplicate heading or progress", async () => {
  using app = await start();
  await app.press("id:build");
  expect(app.count("id:build:progress")).toBe(0);
  expect(app.count("id:build-nested:work")).toBe(0);
  expect(app.layout("id:read-images:icon")!.x).toBe(app.layout("id:build:title")!.x);
  expect(app.layout("id:read-images")!.height).toBe(28);
  expect(app.spanStyle("text:The cache keys need review.").fontSize).toBeLessThan(
    app.spanStyle("text:I will inspect the build and tests.").fontSize,
  );
});
test("SubagentsDoneOpened preserves nested result through parent run disclosure", async () => {
  using app = await start();
  await app.press("done");
  await app.press("id:build:run");
  await app.press("id:build");
  expect(app.count("id:build-nested:work")).toBe(0);
  expect(app.count("id:read-build:run")).toBe(0);
  for (const id of ["read-build", "read-cache", "read-images", "profile", "search"])
    expect(app.layout(`id:${id}:icon`)!.x).toBe(app.layout("id:build:title")!.x);
  expect(app.texts()).toContain("Result");
  expect(
    app.spanStyle("text:Result").color === app.spanStyle("text:Image optimization takes most of the build.").color,
  ).toBe(false);
  await app.press("id:build:run");
  expect(app.shows("id:report")).toBe(false);
  await app.press("id:build:run");
  expect(app.shows("id:report")).toBe(true);
});
test("SubagentOutcomes replaces automatic metadata and keeps empty steps inert", async () => {
  using app = await start();
  await app.press("outcomes");
  for (const text of ["3 steps", "No steps", "Failed", "Stopped", "Waiting for you"])
    expect(app.texts()).toContain(text);
  expect(app.count("id:empty >> role:button")).toBe(0);
  expect(app.texts().some((t) => t.includes("exit 9") || t.includes("+4"))).toBe(false);
  expect(app.accessibility("id:waiting")?.expanded).toBe(false);
  expect(app.count("id:waiting >> role:progressbar")).toBe(0);
  expect(app.shows("id:waiting:progress")).toBe(true);
});
