// Actual code text keeps its x coordinate through folded native previews and expansion.
import { expect, open, test } from "nsh/test";
for (const count of [9, 10, 99, 100, 499, 500, 501, 999, 1000, 5000])
  for (const wrap of [false, true])
    test(`code gutter keeps text x on expansion at ${count} lines with wrap ${wrap}`, async () => {
      using app = await open("./fixtures/code-gutter.tsx", {
        platform: "macos",
        width: 800,
        height: 600,
        storage: { count: String(count), wrap: String(wrap) },
      });
      await app.waitFor(`role:button[Show all ${count} lines]`);
      const text = () => app.texts().filter((value) => value.startsWith("const line0"));
      // Wrapped native gutters contain invisible measurement text before the displayed code.
      const codeX = () => {
        const value = text().at(-1)!;
        return app.layout(`text:${value} >> nth=${app.count(`text:${value}`) - 1}`)!.x;
      };
      const before = codeX();
      await app.press(`Show all ${count} lines`);
      expect(codeX()).toBe(before);
      await app.press("Collapse");
      expect(codeX()).toBe(before);
    });

test("Markdown LongFence keeps code text x when five thousand lines expand", async () => {
  using app = await open("./fixtures/code-gutter-markdown.tsx", { platform: "macos", width: 800, height: 600 });
  await app.waitFor("role:button[Show all 5000 lines]");
  const codeX = () => {
    const value = app.texts().find((text) => text.startsWith('const line0 = "sample";'))!;
    return app.layout(`text:${value}`)!.x;
  };
  const before = codeX();
  // agentui's bar is two spans ("Show all", "5000 lines"): the button by its name.
  await app.press("role:button[Show all 5000 lines]");
  expect(codeX()).toBe(before);
});
