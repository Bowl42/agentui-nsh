// Surfaces retains measured block disclosure and readable inherited ink in both appearances.
import { test, open, expect } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const)
  test(`Surfaces block bubbles measure fold controls and preserve ink in ${colorScheme}`, async () => {
    using app = await open("fixtures/bubble-block.tsx", { width: 700, height: 900, colorScheme });
    expect(app.shows("text:Inline message")).toBe(true);
    expect(app.spanStyle("id:clamp-default >> text:Sample line 2").color).toBe(
      app.spanStyle("text:Inline message").color,
    );
    expect(
      app.spanStyle("id:clamp-default >> text:Sample line 2").color ===
        app.spanStyle("id:clamp-secondary >> text:Sample line 2").color,
    ).toBe(false);
    for (const variant of ["default", "secondary", "muted", "outline"]) {
      const root = `id:clamp-${variant}`;
      await app.waitUntil(() => app.count(`${root} >> role:button[Show all]`) === 1);
      expect(app.layout(`${root}:content`)!.height).toBe(40);
      expect(app.spanStyle(`${root} >> text:Show all`).color).toBe(
        app.spanStyle(`${root} >> text:Sample line 2`).color,
      );
      await app.press(`${root} >> role:button[Show all]`);
      expect(app.layout(`${root}:content`)!.height).toBeGreaterThan(40);
      await app.press(`${root} >> role:button[Show less]`);
      expect(app.layout(`${root}:content`)!.height).toBe(40);
    }
  });
