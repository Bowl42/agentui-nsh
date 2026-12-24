// Diff signs, line backgrounds and text decoration remain grayscale in both appearances.
import { test, open, expect } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const)
  test(`code line variants preserve grayscale distinctions in ${colorScheme}`, async () => {
    const app = await open("fixtures/code-line-variants.tsx", { platform: "macos", colorScheme });
    await app.wait(20);
    expect(app.layout("id:variants:line-1")!.width).toBe(app.layout("id:variants")!.width - 2);
    const plain = app.viewStyle("id:variants:line-0")!,
      added = app.viewStyle("id:variants:line-1")!,
      removed = app.viewStyle("id:variants:line-2")!,
      highlighted = app.viewStyle("id:variants:line-3")!;
    expect(plain.backgroundColor).toBe(removed.backgroundColor);
    expect(added.backgroundColor).not.toBe(plain.backgroundColor);
    expect(highlighted.backgroundColor).not.toBe(added.backgroundColor);
    expect(app.spanStyle('text:const line = "removed"')!.lineThrough).toBe(true);
    expect(app.spanStyle('text:const line = "removed"')!.color).toBe(app.spanStyle("text:Subtle ink")!.color);
    expect(app.spanStyle("text:+")!.color).toBe(app.spanStyle("text:Normal ink")!.color);
    expect(app.spanStyle("text:−")!.color).toBe(app.spanStyle("text:Subtle ink")!.color);
    expect(app.layout("id:variants:text-0")!.x).toBe(app.layout("id:variants:text-3")!.x);
    await app.press("id:variants >> role:button[Copy]");
    expect(app.clipboard()).toBe(
      'const line = "default"\nconst line = "added"\nconst line = "removed"\nconst line = "highlighted"',
    );
    expect(app.viewStyle("id:highlight:line-1")!.backgroundColor).toBe(
      app.viewStyle("id:highlight:line-2")!.backgroundColor,
    );
    expect(app.viewStyle("id:highlight:line-0")!.backgroundColor).toBe(
      app.viewStyle("id:highlight:line-3")!.backgroundColor,
    );
    try {
      await app.screenshot(`out/code-line-variants-${colorScheme}.png`);
    } catch (e) {
      if (!String(e).includes("a screenshot needs a real platform")) throw e;
    }
  });
