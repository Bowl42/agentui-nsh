// Scroll constraints, keyboard reachability and isolated offsets reproduce source viewport plays.
import { test, open, expect } from "nsh/test";
test("scroll area vertical is keyboard reachable and scrolls independently", async () => {
  const app = await open("fixtures/scroll-area-stories.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:vertical")?.opacity).toBe(0.75);
  await app.scroll("id:vertical", 500);
  expect(app.texts()).not.toContain("Vertical: 0");
  expect(app.texts()).toContain("Horizontal: 0");
  expect(app.layout("id:vertical")!.height).toBe(288);
});
test("scroll area horizontal is keyboard reachable and retains its viewport width", async () => {
  const app = await open("fixtures/scroll-area-stories.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:horizontal")?.opacity).toBe(0.75);
  await app.scroll("id:horizontal", 250);
  expect(app.texts()).not.toContain("Horizontal: 0");
  expect(app.texts()).toContain("Vertical: 0");
  expect(app.layout("id:horizontal")!.width).toBe(384);
});
test("scroll area max height shrinks short content and constrains long content", async () => {
  const app = await open("fixtures/scroll-area-stories.tsx", { platform: "macos" });
  expect(app.layout("id:short")!.height).toBeLessThan(192);
  expect(app.layout("id:maximum")!.height).toBe(192);
  await app.scroll("id:maximum", 300);
  expect(app.texts()).not.toContain("Maximum: 0");
  expect(app.texts()).toContain("Vertical: 0");
});
