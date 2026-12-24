// Joined toggle stories verify native selection, inherited size, spacing and vertical placement.
import { test, open, expect } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const)
  test(`outline toggles release the previous selection in ${colorScheme}`, async () => {
    const app = await open("fixtures/toggle-joined.tsx", { colorScheme, platform: "macos" });
    expect(app.accessibility("role:button[All runs]")?.pressed).toBe("true");
    await app.press("role:toolbar[Filter] >> role:button[Failed]");
    expect(app.accessibility("role:button[All runs]")?.pressed).toBe("false");
    expect(app.accessibility("role:toolbar[Filter] >> role:button[Failed]")?.pressed).toBe("true");
    try {
      await app.screenshot(`out/ui-round-toggle-${colorScheme}.png`);
    } catch (error) {
      if (!String(error).includes("a screenshot needs a real platform")) throw error;
    }
    if (colorScheme === "dark") {
      await app.hover("role:button[All runs]");
      expect(app.viewStyle("role:button[All runs]")?.backgroundColor).not.toBe(
        app.viewStyle("role:toolbar[Filter] >> role:button[Failed]")?.backgroundColor,
      );
    }
  });
test("outline icon toggles inherit small size and share adjoining edges", async () => {
  const app = await open("fixtures/toggle-joined.tsx");
  const first = app.layout("id:bold")!,
    second = app.layout("id:italic")!;
  expect(first.height).toBe(28);
  expect(second.x).toBe(first.x + first.width);
  await app.press("id:bold");
  await app.press("id:italic");
  expect(app.accessibility("id:bold")?.pressed).toBe("true");
  expect(app.accessibility("id:italic")?.pressed).toBe("true");
});
test("spaced outline toggles retain eight points between independent outlines", async () => {
  const app = await open("fixtures/toggle-joined.tsx");
  const first = app.layout("id:today")!,
    second = app.layout("id:week")!;
  expect(second.x - first.x - first.width).toBe(8);
  expect(second.height).toBe(28);
});
test("vertical outline toggles join equal-width rows without gaps", async () => {
  const app = await open("fixtures/toggle-joined.tsx");
  const first = app.layout("id:all")!,
    second = app.layout("id:running")!;
  expect(second.y).toBe(first.y + first.height);
  expect(second.width).toBe(first.width);
  expect(first.height).toBe(28);
});
