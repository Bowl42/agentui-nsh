// Source card spacing, edge-to-edge keyboard region and image composition stories.
import { test, open, expect } from "nsh/test";
test("card custom spacing follows keyboard selection across header content and footer", async () => {
  const app = await open("fixtures/card-compositions.tsx", { platform: "macos" });
  const card = app.layout("id:custom")!;
  expect(app.accessibility("id:spacing-0")?.pressed).toBe("true");
  expect(app.layout("text:Release health")!.x - card.x).toBe(17);
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:spacing-1")?.pressed).toBe("true");
  expect(app.layout("text:Release health")!.y - card.y).toBe(25);
  expect(app.accessibility("id:spacing-0")?.pressed).toBe("false");
  for (const selector of ["text:Release health", "text:Checks passed", "id:review"])
    expect(app.layout(selector)!.x - card.x).toBe(25);
  await app.keyboard.press("right");
  await app.keyboard.press("enter");
  for (const selector of ["text:Release health", "text:Checks passed", "id:review"])
    expect(app.layout(selector)!.x - card.x).toBe(33);
});
test("card edge-to-edge terms region takes keyboard focus and scrolls inside its card", async () => {
  const app = await open("fixtures/card-compositions.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:terms")?.opacity).toBe(0.75);
  expect(app.accessibility("id:terms")?.name).toBe("Terms");
  const card = app.layout("id:terms-card")!,
    edge = app.layout("id:edge")!,
    before = app.layout("text:Term 1: Keep workspace access appropriate.")!.y;
  expect(edge.width).toBe(card.width - 2);
  expect(edge.x).toBe(card.x + 1);
  await app.scroll("id:terms", 200);
  expect(app.layout("text:Term 1: Keep workspace access appropriate.")!.y).toBeLessThan(before);
  expect(app.layout("id:terms-card")!.y).toBe(card.y);
});
test("card image keeps its accessible name aspect ratio and full content width", async () => {
  const app = await open("fixtures/card-compositions.tsx", { platform: "macos" });
  const card = app.layout("id:image-card")!,
    cover = app.layout("id:cover")!;
  expect(app.accessibility("id:cover")?.name).toBe("Abstract cover");
  expect(cover.width).toBe(card.width - 2);
  expect(cover.y).toBe(card.y + 1);
  expect(Math.abs(cover.width / cover.height - 16 / 9)).toBeLessThan(0.02);
  expect(app.layout("text:Research agent")!.y).toBeGreaterThan(cover.y + cover.height);
  await app.press("role:button[Add to workspace]");
  expect(app.texts()).toContain("Result: Added");
});
