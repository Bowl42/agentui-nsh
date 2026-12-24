// Ports the source SubagentLongResult play using measured native rich paragraph children.
import { test, open, expect } from "nsh/test";
test("SubagentLongResult folds rich paragraphs at six lines and expands the whole report", async () => {
  using app = await open("fixtures/turn-rich-result.tsx", { platform: "macos", width: 600, height: 1000 });
  await app.waitFor("role:button[Show all]");
  await app.waitFor("text:All paragraphs mounted");
  const cut = app.layout("id:result")!.height;
  expect(cut).toBeLessThan(220);
  await app.press("Show all");
  await app.waitUntil(() => app.layout("id:result")!.height > cut + 60);
  expect(app.shows("role:button[Show less]")).toBe(true);
  expect(app.texts().some((t) => t.startsWith("Finding 8."))).toBe(true);
  await app.press("Show less");
  expect(app.layout("id:result")!.height).toBe(cut);
});
