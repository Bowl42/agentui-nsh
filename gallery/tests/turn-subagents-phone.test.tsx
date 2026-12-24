// Native phone geometry for composed subagents.
import { test, expect } from "nsh/test";
import { openPhoneGeometry } from "./phone-geometry";
import { isHeadless, supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("SubagentsPhone uses touch rows and smaller progress within the phone width", async () => {
  const headless = await isHeadless();
  using app = await openPhoneGeometry("fixtures/turn-subagents.tsx", { width: 390, height: 844 });
  expect(app.layout("id:build")!.height).toBe(36);
  expect(app.spanStyle("text:Exploring the build").fontSize).toBe(15);
  expect(app.spanStyle("text:Reading scripts/images.ts").fontSize).toBe(14);
  expect(app.texts()).toContain("4 steps");
  await app.press("id:build");
  expect(app.layout("id:read-images")!.height).toBe(36);
  expect(app.shows("text:Starting")).toBe(true);
  const parent = app.layout("id:outer")!,
    nested = app.layout("id:build-nested")!;
  expect(nested.x + nested.width).toBeLessThanOrEqual(parent.x + parent.width);
  if (!headless) {
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/turn-subagents-phone-${scheme}.png`);
    }
  }
});
