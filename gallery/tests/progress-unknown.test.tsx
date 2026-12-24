// Source unknown progress is named, hides percentages and survives a known/unknown transition.
import { test, open, expect } from "nsh/test";
for (const reducedMotion of [false, true])
  test(`indeterminate progress hides its percentage with reduced motion ${reducedMotion}`, async () => {
    const app = await open("fixtures/progress-unknown.tsx", { platform: "macos", reducedMotion, clock: {} });
    expect(app.count("role:progressbar[Connecting]")).toBe(1);
    expect(app.texts().some((text) => text.includes("%"))).toBe(false);
    await app.clock!.runFor(500);
    try {
      await app.screenshot(`out/ui-round-progress-${reducedMotion}-a.png`);
    } catch (error) {
      if (!String(error).includes("a screenshot needs a real platform")) throw error;
    }
    await app.clock!.runFor(500);
    try {
      await app.screenshot(`out/ui-round-progress-${reducedMotion}-b.png`);
    } catch (error) {
      if (!String(error).includes("a screenshot needs a real platform")) throw error;
    }
    await app.press("role:button[Toggle extent]");
    expect(app.texts()).toContain("50%");
    await app.press("role:button[Toggle extent]");
    expect(app.texts().some((text) => text.includes("%"))).toBe(false);
  });
