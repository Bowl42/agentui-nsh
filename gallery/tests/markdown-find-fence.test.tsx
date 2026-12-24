// Verifies source-offset mapping and conversation Find revealing a bounded, highlighted late code line.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
import { TextView } from "nsh/base";
import { revealMarkdownCode } from "../../src/internal/markdown-find";
test("bounded code reveal preserves the simultaneous conversation jump", async () => {
  using app = await open("./fixtures/markdown-find-bounded.tsx", { platform: "macos", width: 900, height: 600 });
  await app.waitFor("id:bounded:scroll");
  await app.press("Find line");
  await app.waitUntil(() => {
    const chunk = app.layout("id:bounded:chunks:code-2944");
    const reader = app.layout("id:bounded:scroll");
    if (!chunk || !reader) return false;
    const y = chunk.y + 55 * 20;
    return y >= reader.y && y + 20 <= reader.y + reader.height;
  });
  expect(Math.abs(app.layout("id:reply")!.y - app.layout("id:conversation")!.y)).toBeLessThanOrEqual(1);
});
test("fence search maps duplicate fences, CRLF and unfinished tilde fences to the selected source line", () => {
  for (const source of ["```ts\nsam\n```\n\n```ts\nsam\n```", "~~~ts\r\nacme\r\nsam"]) {
    const start = source.lastIndexOf("sam");
    const mapped = revealMarkdownCode(TextView.parse(source), source, { start, end: start + 3 });
    const blocks = mapped.document.blocks.filter((block) => block.type === "codeBlock");
    expect(blocks[blocks.length - 1].id).toBe(mapped.id);
    if (blocks.length > 1) expect(blocks[0].id === mapped.id).toBe(false);
    expect(mapped.line).toBe(source.startsWith("~~~") ? 1 : 0);
  }
});
for (const suffix of ["", "-reply", "-header", "-tail", "-far"])
  for (const colorScheme of ["light", "dark"] as const)
    test(
      "conversation Find expands a 5000-line fence and puts highlighted line 3000 on screen " + colorScheme + suffix,
      async () => {
        using app = await open(`./fixtures/markdown-find-fence${suffix}.tsx`, {
          platform: "macos",
          width: 900,
          height: 700,
          colorScheme,
        });
        const far = suffix === "-far";
        if (far) expect(app.shows("id:before-0")).toBe(true);
        expect(app.shows("role:button[Show all 5000 lines]")).toBe(!far);
        const query = far || suffix === "-tail" ? "z" : "amberneedle";
        for (const key of query) await app.keyboard.press(key);
        // Only onNavigate publishes the matched source, after the enclosing row jump.
        await app.waitFor(`id:navigation-${query}`);
        const target = "id:markdown:code:markdown-find-target:chunks:chunk-2944";
        // The chunk can mount before the parent scroll lands. Line 2999 is 55 rows into it.
        const lineHeight = 20;
        let geometry = "";
        const settled = () => {
          const previous = geometry;
          geometry = "missing chunk, viewport or header";
          const chunk = app.layout(target);
          const viewport = app.layout("id:conversation");
          const header = app.layout("id:markdown:code:markdown-find-target:header");
          if (!chunk || !viewport || !header) return false;
          const y = chunk.y + 55 * lineHeight;
          const top = viewport.y + header.height;
          const bottom = viewport.y + viewport.height;
          geometry = `line [${y}, ${y + lineHeight}], visible [${top}, ${bottom}]`;
          return geometry === previous && y >= top && y + lineHeight <= bottom;
        };
        try {
          await app.waitUntil(settled);
        } catch (error) {
          throw new Error(`${geometry}: ${error}`);
        }
        // agentui's count label, "1 of 1".
        expect(app.texts()).toContain("1 of 1");
        expect(app.shows("role:button[Show all 5000 lines]")).toBe(false);
        expect(app.texts().some((text) => text.includes(`value3000 = 3000 // ${query}`))).toBe(true);
        // agentui's find bar shows no excerpt of the match: the code's span is the only one.
        expect(app.spanStyle(`text:${query} >> nth=0`)?.backgroundColor).toBeTruthy();
        if (!(await isHeadless())) await app.screenshot(`out/markdown-find-fence${suffix}-${colorScheme}.png`);
      },
    );
