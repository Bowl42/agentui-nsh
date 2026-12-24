// Source Text: readable terminal output folds after twelve lines and has no JSON mode.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
test("Text renders ANSI output without escapes and expands its twelve-line preview", async () => {
  using app = await open("./fixtures/tool-ansi.tsx", { platform: "macos", width: 600, height: 800 });
  expect(app.count("role:button[Raw JSON]")).toBe(0);
  const text = () => app.texts().join("\n");
  expect(text()).toContain("test 1 passed");
  expect(text()).toContain("test 12 passed");
  expect(text()).not.toContain("test 13 passed");
  expect(text()).not.toContain("\x1b");
  await app.press("Show all");
  await app.waitUntil(() => app.texts().join("\n").includes("test 20 passed"));
  // agentui's output is a CodeBlock whose fold button is named by its words and its length.
  expect(app.accessibility("role:button[Show less 20 lines]")?.expanded).toBe(true);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.wait(150);
      await app.screenshot(`out/tool-ansi-${scheme}.png`);
    }
});
