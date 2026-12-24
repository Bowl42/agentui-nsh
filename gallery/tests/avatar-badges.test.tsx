// Source WithBadge size matrix keeps decorative marks at the trailing lower edge.
import { test, open, expect } from "nsh/test";
test("avatar dot plus and check badges follow all three avatar sizes", async () => {
  const app = await open("fixtures/avatar-badges.tsx", { platform: "macos" });
  for (let row = 0; row < 3; row++)
    for (const [size, width] of [
      ["sm", 8],
      ["default", 10],
      ["lg", 12],
    ] as const) {
      const avatar = app.layout(`id:avatar-${row}-${size}`)!,
        badge = app.layout(`id:badge-${row}-${size}`)!;
      expect(badge.width).toBe(width);
      expect(badge.height).toBe(width);
      expect(Math.abs(avatar.x + avatar.width - badge.x - badge.width)).toBeLessThanOrEqual(1);
      expect(Math.abs(avatar.y + avatar.height - badge.y - badge.height)).toBeLessThanOrEqual(1);
      expect(app.accessibility(`id:badge-${row}-${size}`)?.role).toBe(undefined);
    }
  expect(app.count("role:image[sam]")).toBe(9);
  expect(app.texts().filter((text) => text === "SA").length).toBe(9);
});
