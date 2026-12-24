// Bubbles preserve source width, grouping, theme surfaces and disclosure behavior.
import { test, open, expect } from "nsh/test";
test("bubble default wraps content within its surface", async () => {
  const app = await open("fixtures/bubble-stories.tsx", { platform: "macos" });
  const outer = app.layout("id:first")!,
    text = app.layout("text:First message")!;
  expect(text.x).toBeGreaterThan(outer.x);
  expect(text.x + text.width).toBeLessThan(outer.x + outer.width);
  expect(text.y).toBeGreaterThan(outer.y);
  expect(outer.width).toBeLessThan(app.layout("id:group")!.width);
});
test("bubble alignment constrains long replies to eighty percent", async () => {
  const app = await open("fixtures/bubble-stories.tsx", { platform: "macos" });
  const group = app.layout("id:group")!,
    first = app.layout("id:first")!,
    end = app.layout("id:end")!;
  expect(first.x).toBe(group.x);
  expect(end.x + end.width).toBe(group.x + group.width);
  expect(end.width).toBeLessThanOrEqual(group.width * 0.8 + 1);
  expect(end.height).toBeGreaterThan(first.height);
});
test("bubble grouped messages maintain eight point rhythm", async () => {
  const app = await open("fixtures/bubble-stories.tsx", { platform: "macos" });
  const first = app.layout("id:first")!,
    second = app.layout("id:second")!;
  expect(second.y - first.y - first.height).toBe(8);
  expect(second.x).toBe(first.x);
});
for (const colorScheme of ["light", "dark"] as const)
  test(`bubble variants resolve surface and text colors in ${colorScheme}`, async () => {
    const app = await open("fixtures/bubble-stories.tsx", { platform: "macos", colorScheme });
    for (const variant of ["default", "secondary", "muted", "tinted", "outline", "ghost", "destructive"]) {
      expect(app.viewStyle(`id:surface-${variant}`)?.backgroundColor).toBe(
        app.viewStyle(`id:probe-${variant}`)?.backgroundColor,
      );
      const ref =
        variant === "default"
          ? "Primary ink"
          : variant === "secondary"
            ? "Secondary ink"
            : variant === "destructive"
              ? "Error ink"
              : "Normal ink";
      expect(app.spanStyle(`text:${variant}`).color).toBe(app.spanStyle(`text:${ref}`).color);
    }
  });
test("bubble disclosure follows Tab Enter and Space with updated labels", async () => {
  const app = await open("fixtures/bubble-stories.tsx", { platform: "macos", reducedMotion: true });
  expect(app.accessibility("id:disclosure")?.expanded).toBe(false);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.wait(200);
  expect(app.accessibility("id:disclosure")?.expanded).toBe(true);
  expect(app.texts()).toContain("Show less");
  expect(app.shows("text:The menu needs its hover state.")).toBe(true);
  await app.keyboard.press("space");
  await app.wait(200);
  expect(app.accessibility("id:disclosure")?.expanded).toBe(false);
  expect(app.texts()).toContain("Show more");
});
test("bubble read-only reactions expose one labelled image hanging three-quarters below the bubble", async () => {
  const app = await open("fixtures/bubble-stories.tsx", { platform: "macos" });
  expect(app.count("role:image[Reactions: thumbs up]")).toBe(1);
  const outer = app.layout("id:reacted")!,
    reaction = app.layout("id:reactions")!;
  // agentui src/components/ui/bubble.tsx:96 (af666c4): min-h-6 pill positioned 3/4 (18pt)
  // past the bubble edge via layout so nsh's overflow and hit area include it.
  expect(reaction.y).toBeLessThan(outer.y + outer.height);
  expect(reaction.y + reaction.height).toBe(outer.y + outer.height + 18);
  expect(app.count("id:reactions >> role:button")).toBe(0);
});
