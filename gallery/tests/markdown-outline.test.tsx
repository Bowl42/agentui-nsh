// Exercises source Beside interactions against automatically registered, measured native headings.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("Beside discovers Markdown headings and tracks heading jumps and manual scrolling " + colorScheme, async () => {
    using app = await open("./fixtures/markdown-outline.tsx", {
      platform: "macos",
      width: 1000,
      height: 700,
      colorScheme,
    });
    await app.waitFor("role:button[Performance]");
    expect(app.texts().some((text) => text.includes("performance:2:measured"))).toBe(true);
    expect(app.accessibility("role:button[Summary]")?.selected).toBe(true);
    await app.press("role:button[Performance]");
    await app.waitUntil(() => app.accessibility("role:button[Performance]")?.selected === true);
    const viewport = app.layout("id:outline:scroll")!;
    expect(Math.abs(app.layout("id:answer:heading:performance")!.y - viewport.y)).toBeLessThanOrEqual(24);
    await app.scroll("id:outline:scroll", -500);
    await app.waitUntil(() => app.accessibility("role:button[Summary]")?.selected === true);
    await app.press("role:button[Next section]");
    await app.waitUntil(() => app.accessibility("role:button[Performance]")?.selected === true);
    if (!(await isHeadless())) await app.screenshot(`out/markdown-outline-${colorScheme}.png`);
    await app.press("Prepend heading");
    await app.waitFor("role:button[Introduction]");
    expect(app.count("id:answer:heading:performance")).toBe(1);
    await app.press("Replace answer");
    await app.waitUntil(() => app.count("role:button[Performance]") === 0);
    expect(app.texts()).toContain("only:2:measured");
  });
