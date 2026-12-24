// Ports PhoneShellBar and verifies that shell and device insets combine by maximum, not addition.
import { test, expect } from "nsh/test";
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { isHeadless, supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
for (const colorScheme of ["light", "dark"] as const)
  iosTest(`ViewerOverlay PhoneShellBar: dock clears changing shell and safe-area bounds in ${colorScheme}`, async () => {
    const headless = await isHeadless();
    using app = await openPhoneGeometry("./fixtures/overlay-shell-bar.tsx", {
      width: 390,
      height: 844,
      safeArea: { top: 44, right: 0, bottom: 64, left: 0 },
    });
    await app.setColorScheme(colorScheme);
    await app.press("Open");
    const { window, safe } = phoneMetrics(app);
    const padding = () => {
      const dock = app.layout("id:viewer-overlay-dock")!,
        message = app.layout("id:message")!;
      expect(dock.y + dock.height).toBe(window.height);
      return dock.y + dock.height - message.y - message.height;
    };
    expect(padding()).toBe(Math.max(12, 40, safe.bottom));
    await app.press("Taller shell bar");
    expect(padding()).toBe(Math.max(12, 80, safe.bottom));
    if (!headless) await app.screenshot(`out/overlay-shell-bar-${colorScheme}.png`);
    await app.press("Remove shell bar");
    expect(padding()).toBe(Math.max(12, safe.bottom));
  });
