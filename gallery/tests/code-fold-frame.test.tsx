// Fold geometry: whole source lines and a full-width 36pt footer inside the card border.
import { test, open, expect } from "nsh/test";
test("code folding keeps whole lines and a full-width footer before and after expansion", async () => {
  const app = await open("fixtures/code-show-more.tsx", { platform: "macos" });
  const card = app.layout("id:fold")!,
    code = app.layout("id:fold:content")!,
    foot = app.layout("role:button[Show all 30 lines]")!;
  // agentui's content: its 12 lines, 8pt over them under a header and 12pt under them.
  expect(code.height).toBe(12 * 20 + 8 + 12);
  expect(foot.width).toBe(card.width - 2);
  expect(foot.height).toBe(36);
  expect(foot.y + foot.height).toBe(card.y + card.height - 1);
  expect(app.count("role:button[Collapse]")).toBe(0);
  try {
    await app.screenshot("out/code-fold-frame.png");
  } catch (e) {
    if (!String(e).includes("a screenshot needs a real platform")) throw e;
  }
  await app.press("role:button[Show all 30 lines]");
  expect(app.layout("id:fold:content")!.height).toBe(30 * 20 + 8 + 12);
  await app.press("role:button[Show less 30 lines]");
  expect(app.layout("id:fold:content")!.height).toBe(code.height);
});
