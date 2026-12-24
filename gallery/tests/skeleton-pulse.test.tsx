// Native captures distinguish the pulse from a reduced-motion stationary placeholder.
import { test, open, expect } from "nsh/test";
for (const reducedMotion of [false, true])
  test(`skeleton pulse paint comparison with reduced motion ${reducedMotion}`, async () => {
    const app = await open("fixtures/skeleton-pulse.tsx", { platform: "macos", clock: {}, reducedMotion });
    expect(app.layout("id:pulse")!.width).toBe(192);
    await app.clock!.runFor(100);
    let first: Uint8Array;
    try {
      first = await app.screenshot(`out/skeleton-pulse-${reducedMotion}-a.png`);
    } catch (e) {
      if (!String(e).includes("a screenshot needs a real platform")) throw e;
      return;
    }
    await app.clock!.runFor(900);
    const second = await app.screenshot(`out/skeleton-pulse-${reducedMotion}-b.png`);
    const identical = first.length === second.length && first.every((byte, index) => byte === second[index]);
    expect(identical).toBe(reducedMotion);
  });
