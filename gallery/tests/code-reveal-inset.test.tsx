// Compare target geometry with the sticky header, not just the outer conversation bounds.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
for (const wrap of [false, true])
  for (const size of ["default", "sm"])
    test(`revealed code line clears its ${size} sticky header with wrap ${wrap}`, async () => {
      using app = await open("./fixtures/code-reveal-inset.tsx", {
        platform: "macos",
        width: 800,
        height: 600,
        storage: { wrap: String(wrap), size },
      });
      await app.press("Find line 3000");
      const selector = wrap ? "id:code:chunks:row-2999" : "id:code:chunks:code-2944";
      await app.waitFor(selector);
      const targetY = () => app.layout(selector)!.y + (wrap ? 0 : 55 * 20);
      await app.waitUntil(() => targetY() >= app.layout("id:reader")!.y + (size === "sm" ? 32 : 36) - 1);
      const header = app.layout("id:code:header")!;
      expect(targetY()).toBeGreaterThanOrEqual(header.y + header.height - 1);
      const reader = app.layout("id:reader")!;
      expect(targetY() + 20).toBeLessThanOrEqual(reader.y + reader.height);
      if (!(await isHeadless())) await app.screenshot(`out/code-reveal-${size}-${wrap}.png`);
    });
