// Checks native span styling and line wrapping; native captures retain evidence of the unsupported inset border.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("inline code keeps source-sized muted spans in one text flow and wraps in the paragraph", async () => {
  const native = !(await isHeadless());
  using app = await open("./fixtures/markdown-inline-code-chip.tsx", { platform: "macos", width: 700, height: 500 });
  for (const scheme of ["light", "dark"] as const) {
    await app.setColorScheme(scheme);
    const code = app.spanStyle("id:short >> text:linux-box");
    expect(code.fontSize).toBe(13);
    expect(code.fontFamily).toContain("monospace");
    expect(code.backgroundColor?.slice(-2)).toBe("99");
    const styled = app.layout("id:code-probe >> text:linux-box")!;
    const reference = app.layout("id:unpad >> text:linux-box")!;
    expect(styled.width).toBe(reference.width);
    const paragraph = "The sample passes on linux-box, then continues.";
    expect(app.spanStyle("id:short >> text:" + paragraph).fontSize).toBe(16);
    expect(app.spanStyle("id:short >> text:" + paragraph).lineHeight).toBe(28);
    expect(styled.height).toBe(28);
    expect(reference.height).toBe(28);
    const long = "acme/packages/cache/".repeat(8);
    expect(app.layout("text:Use " + long + " here.")!.height).toBeGreaterThan(28);
    expect(app.layout("id:wrapped")!.width).toBe(256);
    if (native) await app.screenshot(`out/markdown-inline-code-${scheme}.png`);
  }
});
