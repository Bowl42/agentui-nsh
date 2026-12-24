// Icon-only toggle naming, independent state, and selected surface contrast.
import { test, open, expect } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const)
  test(`bookmark icon toggle has a named selected surface in ${colorScheme}`, async () => {
    const app = await open("fixtures/toggle-icon.tsx", { platform: "macos", colorScheme });
    expect(app.accessibility("id:icon")?.name).toBe("Bookmark");
    expect(app.accessibility("id:icon")?.pressed).toBe("true");
    const selected = app.viewStyle("id:icon")?.backgroundColor;
    await app.press("id:icon");
    await app.hover("id:outside");
    expect(app.accessibility("id:icon")?.pressed).toBe("false");
    expect(app.viewStyle("id:icon")?.backgroundColor).not.toBe(selected);
    await app.press("id:labelled");
    expect(app.accessibility("id:labelled")?.pressed).toBe("true");
    expect(app.accessibility("id:icon")?.pressed).toBe("false");
    expect(app.layout("id:icon")!.height).toBe(32);
  });
