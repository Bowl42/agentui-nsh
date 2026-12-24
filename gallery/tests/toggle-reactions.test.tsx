// Source WithIcons keeps multiple reactions independent and compact with separated targets.
import { test, open, expect } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const)
  test(`reaction toggles keep independent pressed states in ${colorScheme}`, async () => {
    const app = await open("fixtures/toggle-reactions.tsx", { platform: "macos", colorScheme });
    const star = app.layout("role:button[Star]")!,
      heart = app.layout("role:button[Heart]")!;
    expect(star.height).toBe(28);
    expect(heart.x - star.x - star.width).toBe(8);
    await app.press("role:button[Star]");
    await app.press("role:button[Heart]");
    expect(app.accessibility("role:button[Star]")?.pressed).toBe("true");
    expect(app.accessibility("role:button[Heart]")?.pressed).toBe("true");
    expect(app.accessibility("role:button[Bookmark]")?.pressed).toBe("false");
    try {
      await app.screenshot(`out/reactions-${colorScheme}.png`);
    } catch (e) {
      if (!String(e).includes("a screenshot needs a real platform")) throw e;
    }
    await app.press("role:button[Star]");
    expect(app.accessibility("role:button[Star]")?.pressed).toBe("false");
    expect(app.accessibility("role:button[Heart]")?.pressed).toBe("true");
  });
