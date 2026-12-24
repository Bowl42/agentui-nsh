// Verifies bounded preview, complete copying and bounded expansion; search-driven late-line reveal is covered separately.
import { open, test, expect } from "nsh/test";
test("LongFence previews twelve lines and expands a bounded portion while copying all source", async () => {
  using app = await open("./fixtures/markdown-long-fence.tsx", { platform: "macos", width: 800, height: 700 });
  const sourceLines = () =>
    app
      .texts()
      .filter((t) => t.includes("export const value"))
      .join("\n")
      .split("\n")
      .filter((t) => t.includes("export const value"));
  const codeX = () => {
    const value = app.texts().find((text) => text.startsWith("export const value1 ="))!;
    return app.layout(`text:${value}`)!.x;
  };
  expect(sourceLines().length).toBe(12);
  const before = codeX();
  await app.press("role:button[Copy]");
  expect(app.clipboard()!.split("\n").length).toBe(5000);
  expect(app.clipboard()!.endsWith("export const value5000 = 5000 // generated")).toBe(true);
  await app.press("role:button[Show all 5000 lines]");
  await app.waitFor("role:button[Show less 5000 lines]");
  expect(sourceLines().length).toBeGreaterThanOrEqual(64);
  expect(codeX()).toBe(before);
  expect(sourceLines().length).toBeLessThan(5000);
});
