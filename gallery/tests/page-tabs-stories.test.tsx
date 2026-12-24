// Source PageTabs geometry and selection, using native tab and text bounds.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
async function check(platform: "ios" | "macos", width: number) {
  const app = await open("fixtures/page-tabs-stories.tsx", { platform, width, height: 800 });
  const title = app.layout("role:header[Settings]")!,
    list = app.layout("role:tablist[Settings views]")!;
  const first = app.layout("role:tab[Keys] >> text:Keys")!,
    content = app.layout("text:Two keys")!;
  expect(title.y - list.y - list.height).toBe(16);
  expect(list.width).toBe(Math.min(784, width) - 32);
  expect(first.x).toBe(title.x);
  expect(first.x).toBe(content.x);
  await app.press("role:tab[Usage]");
  expect(app.texts()).toContain("No usage yet");
  expect(app.count("text:Two keys")).toBe(0);
}
test("PageTabs aligns its first word and full-width rule with the page column", () => check("macos", 1000));
phoneTest("PageTabsPhone keeps the same start line at phone width", () => check("ios", 390));
