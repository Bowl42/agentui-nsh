// Native paint distinguishes the pending shimmer from reduced-motion static text.
import { open, test, expect } from "nsh/test";
for (const reducedMotion of [false, true])
  test(`Pending text shimmer respects reduced motion ${reducedMotion}`, async () => {
    using app = await open("./fixtures/media-pending-paint.tsx", {
      platform: "macos",
      width: 784,
      height: 500,
      reducedMotion,
    });
    expect(app.count("role:button")).toBe(0);
    expect(app.accessibility("role:group[Generating]")!.busy).toBe(true);
    expect(app.layout("role:group[Generating]")!.height).toBe(240);
    await app.wait(100);
    let first: Uint8Array;
    try {
      first = await app.screenshot(`out/pending-${reducedMotion}-a.png`);
    } catch (e) {
      if (!String(e).includes("a screenshot needs a real platform")) throw e;
      return;
    }
    await app.wait(700);
    const second = await app.screenshot(`out/pending-${reducedMotion}-b.png`);
    expect(first.length === second.length && first.every((b, i) => b === second[i])).toBe(reducedMotion);
  });
