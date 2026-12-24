// Checks native source rows, citation baselines and reveal navigation against agentui Content.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("Content sources preserve note text and show each destination host " + colorScheme, async () => {
    using app = await open("./fixtures/markdown-sources.tsx", { colorScheme, width: 800, height: 900 });
    expect(app.count("role:group[Source]")).toBe(2);
    expect(app.texts()).toContain("Configuration options");
    expect(app.texts()).toContain("Build guide");
    expect(app.texts()).toContain("example.com");
    expect(app.texts()).toContain("docs.example.com");
    const heading = app.layout("text:What changed")!;
    const prose = "text:The cache now follows content.\ufffc The build skips unchanged files.\ufffc";
    expect(app.layout(prose)!.y - heading.y - heading.height).toBe(8);
    const tile = app.layout("role:link[Source 1]")!;
    const paragraph = app.layout(prose)!;
    expect(Math.abs(((tile.y + tile.height / 2 - paragraph.y) % 28) - 14)).toBeLessThanOrEqual(1);
    expect(app.spanStyle("text:What changed").fontSize).toBe(18);
    expect(app.spanStyle("text:The cache now follows content.").fontSize).toBe(16);
    expect(app.spanStyle("text:The cache now follows content.").lineHeight).toBe(28);
    if (!(await isHeadless())) await app.screenshot(`out/markdown-sources-${colorScheme}.png`);
  });

test("Citation marks reveal their own source in a short reading viewport", async () => {
  using app = await open("./fixtures/markdown-sources.tsx", { width: 800, height: 180 });
  const target = "role:group[Source] >> nth=1";
  expect(app.layout(target)!.y).toBeGreaterThan(180);
  await app.press("role:link[Source 2]");
  await app.waitUntil(() => app.layout(target)!.y + app.layout(target)!.height <= 180);
  expect(app.layout(target)!.y).toBeGreaterThanOrEqual(0);
});
