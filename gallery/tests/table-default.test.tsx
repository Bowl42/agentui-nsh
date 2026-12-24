// Covers the source Default table title and size, insets, wrapping, copy and both download formats.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("Default shows title and size aligns cell insets wraps and exports both formats " + colorScheme, async () => {
    using app = await open("./fixtures/table-default.tsx", { platform: "macos", colorScheme, width: 900, height: 800 });
    if (!(await isHeadless())) await app.screenshot(`out/table-default-${colorScheme}.png`);
    expect(app.texts()).toContain("3 rows · 3 columns");
    expect(app.count("role:columnheader")).toBe(3);
    expect(Math.abs(app.layout("text:Deploys by region")!.x - app.layout("text:acme-west")!.x)).toBeLessThanOrEqual(1);
    const long = app.layout("text:" + app.texts().find((t) => t.startsWith("A long note"))!)!;
    expect(long.width).toBeLessThanOrEqual(320);
    expect(long.height).toBeGreaterThan(app.layout("text:acme-west")!.height * 1.5);
    await app.press("role:button[Copy as text]");
    expect(app.clipboard()).toContain('Region\tDeploys\tNote\nacme-west\t42\t"Slow, then ""fixed"""');
    await app.waitFor("role:button[Copied]");
    for (const [label, format, type] of [
      ["CSV", "csv", "text/csv"],
      ["Markdown", "markdown", "text/markdown"],
    ]) {
      await app.press("role:button[Download]");
      await app.press(`role:menuitem[${label}]`);
      const result = JSON.parse(app.texts().find((t) => t.startsWith('{"file"'))!);
      expect(result.format).toBe(format);
      expect(result.file.type).toBe(type);
      expect(result.file.name).toBe(format === "csv" ? "table.csv" : "table.md");
      expect(result.file.text).toContain("acme-west");
    }
  });
