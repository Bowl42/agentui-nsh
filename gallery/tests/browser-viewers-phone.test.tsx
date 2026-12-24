// ViewersOnAPhone: seven toolbars fit a narrow panel and their Back targets include 44-point touch room.
// Note: agentui's ViewerFrame renders `id:viewer-toolbar` inside `role:region[name]` rather than
// the frozen TSX library's `role:toolbar[name]`.
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { test, expect } from "nsh/test";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("Browser ViewersOnAPhone: embedded toolbars fit and back targets retain phone touch room", async () => {
  using app = await openPhoneGeometry("./fixtures/browser-viewers-phone.tsx", { width: 360, height: 640 });
  const { window } = phoneMetrics(app);
  for (const name of [
    "assets",
    "hero.png",
    "demo.mp4",
    "narration.mp3",
    "release-notes.pdf",
    "plans.csv",
    "pnpm dev",
  ]) {
    const tab = app.layout(`role:tab[${name}]`)!;
    const strip = app.layout("id:browser-tab-scroll")!;
    const overflow = tab.x + tab.width - strip.x - strip.width;
    if (overflow > 0) await app.drag("id:browser-tab-scroll", { x: -(overflow + 8) });
    await app.press(`role:tab[${name}]`);
    const toolbar = app.layout(`role:region[${name}] >> id:viewer-toolbar`)!,
      back = app.layout(`role:region[${name}] >> id:viewer-toolbar >> role:button[Back]`)!;
    expect(toolbar.width).toBeLessThanOrEqual(window.width);
    expect(back.x >= toolbar.x).toBe(true);
    expect(back.x + back.width <= toolbar.x + toolbar.width).toBe(true);
    // ViewerTool expands its 28-point visual box by 8 points on each side.
    await app.press(`role:region[${name}] >> id:viewer-toolbar >> role:button[Back]`, {
      position: { x: back.width / 2, y: -6 },
    });
    expect(app.count("role:button[Back]")).toBe(0);
    await app.press("role:button[Forward]");
  }
});
