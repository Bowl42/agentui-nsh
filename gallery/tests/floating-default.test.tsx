// Checks one callback per native activation; captures verify the theme's raised floating surface.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("Default floating action fires once on a raised surface " + colorScheme, async () => {
    using app = await open("./fixtures/floating-default.tsx", {
      platform: "macos",
      colorScheme,
      width: 640,
      height: 480,
    });
    if (!(await isHeadless())) await app.screenshot(`out/floating-default-${colorScheme}.png`);
    await app.press("role:button[Jump to end]");
    expect(app.texts()).toContain("Presses: 1");
    expect(app.layout("role:button[Jump to end]")!.height).toBe(28);
  });
