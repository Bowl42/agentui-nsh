// Source LinkKinds checks custom icons, metadata, chip-aligned hover cards and reverting to a URL.
import { open, test, expect } from "nsh/test";
test("LinkKinds opens a chip-aligned metadata card and restores its address", async () => {
  const app = await open("./fixtures/composer-link-kinds.tsx", { platform: "macos", width: 760, height: 600 });
  await app.waitFor("id:review-icon");
  expect(app.shows("#128 Theme tokens")).toBe(true);
  expect(app.shows("Open")).toBe(true);
  await app.hover("id:editable-chip:https://example.com/guide");
  await app.waitFor("Build the app before publishing the release.");
  expect(app.shows("example.com · fetched 12:04")).toBe(true);
  // Card content is inset 12pt from the native surface, whose start matches its chip.
  const card = app.layout("id:link-card:https://example.com/guide")!,
    chip = app.layout("id:editable-chip:https://example.com/guide")!;
  expect(Math.abs(card.x - 12 - chip.x)).toBeLessThanOrEqual(1);
  await app.press("role:link[Open]");
  await app.waitFor("Opened: https://example.com/guide");
  await app.press("Show as URL");
  await app.waitFor("id:editable-chip:https://example.com/guide", { state: "gone" });
  expect(
    app.texts().some((text) => text.startsWith("Draft: ") && text.endsWith("\nsee https://example.com/guide")),
  ).toBe(true);
  await app.keyboard.press("x");
  expect(app.texts().some((text) => text.startsWith("Draft: ") && text.endsWith("https://example.com/guidex"))).toBe(
    true,
  );
});
