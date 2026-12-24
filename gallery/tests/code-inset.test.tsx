// A Markdown-sized inset remains stable when native previews expand into either renderer.
import { open, test, expect } from "nsh/test";
for (const count of [7, 500, 501])
  for (const wrap of [false, true])
    test(`minimum code inset preserves forty points at ${count} lines with wrap ${wrap}`, async () => {
      using app = await open("./fixtures/code-gutter.tsx", {
        platform: "macos",
        width: 800,
        height: 600,
        storage: { count: String(count), wrap: String(wrap), inset: "40" },
      });
      const codeX = () => {
        const value = app
          .texts()
          .filter((t) => t.startsWith("const line0"))
          .at(-1)!;
        return app.layout(`text:${value} >> nth=${app.count(`text:${value}`) - 1}`)!.x;
      };
      const before = codeX();
      expect(before - app.layout("id:code")!.x - 1).toBe(count === 7 ? 40 : 60);
      await app.press(`Show all ${count} lines`);
      await app.waitFor("role:button[Collapse]");
      expect(codeX()).toBe(before);
      await app.press("Collapse");
      await app.waitFor(`role:button[Show all ${count} lines]`);
      expect(codeX()).toBe(before);
    });
