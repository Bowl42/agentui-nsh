// Source FoldScrolled: sticky opaque header, then reveal the beginning on collapse.
import { test, open, expect } from "nsh/test";
test("scrolled code keeps its collapse action pinned and reveals the folded beginning", async () => {
  const app = await open("fixtures/code-scrolled.tsx", { platform: "macos" });
  await app.scroll("id:scroller", 400);
  const scroll = app.layout("id:scroller")!,
    header = app.layout("id:fold:header")!;
  try {
    await app.screenshot("out/code-sticky.png");
    expect(Math.abs(header.y - scroll.y)).toBeLessThanOrEqual(1);
  } catch (error) {
    if (!String(error).includes("a screenshot needs a real platform")) throw error;
    // Headless layout reports sticky elements at their flow position.
  }
  expect(app.viewStyle("id:fold:header")!.backgroundColor).toBeTruthy();
  await app.press("role:button[Collapse]");
  expect(app.layout("id:fold")!.y).toBeGreaterThanOrEqual(scroll.y);
  expect(app.accessibility("role:button[Show all 30 lines]")!.expanded).toBe(false);
});
