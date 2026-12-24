// Checks reconnecting ink animates only while retrying and respects native reduced motion.
import { open, test, expect } from "nsh/test";
for (const reducedMotion of [false, true])
  test(`Reconnecting shimmers until offline and respects reduced motion ${reducedMotion}`, async () => {
    using app = await open("./fixtures/turn-reconnecting-paint.tsx", {
      platform: "macos",
      width: 700,
      height: 400,
      reducedMotion,
    });
    expect(app.shows("role:group[Reconnecting 2/5]")).toBe(true);
    expect(app.count("role:progressbar")).toBe(0);
    let first: Uint8Array | undefined;
    try {
      first = await app.screenshot(`out/turn-reconnecting-${reducedMotion}-a.png`);
    } catch (error) {
      if (!String(error).includes("a screenshot needs a real platform")) throw error;
    }
    if (first) {
      await app.wait(700);
      const second = await app.screenshot(`out/turn-reconnecting-${reducedMotion}-b.png`);
      expect(first.length === second.length && first.every((byte, i) => byte === second[i])).toBe(reducedMotion);
    }
    await app.press("Stop retrying");
    expect(app.shows("role:group[Disconnected]")).toBe(true);
    expect(app.count("role:progressbar")).toBe(0);
    if (first) {
      await app.wait(200);
      const offline = await app.screenshot(`out/turn-offline-${reducedMotion}-a.png`);
      await app.wait(700);
      const settled = await app.screenshot(`out/turn-offline-${reducedMotion}-b.png`);
      expect(offline.length === settled.length && offline.every((byte, i) => byte === settled[i])).toBe(true);
    }
  });
