// Source WithBorders geometry and native disclosure behavior.
import { test, open, expect } from "nsh/test";
test("bordered accordion keeps separated frames and expands with keyboard", async () => {
  const app = await open("fixtures/accordion-borders.tsx", { platform: "macos", reducedMotion: true });
  const first = app.layout("id:item-0")!,
    second = app.layout("id:item-1")!;
  expect(second.y - first.y - first.height).toBe(8);
  // agentui's trigger takes its padding inside (`px-2.5` on the trigger), so it starts at the
  // item's border; the TSX library inset the trigger itself by 13 points: agentui wins.
  expect(app.layout("id:trigger-0")!.x - first.x).toBe(1);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:trigger-0")?.expanded).toBe(true);
  expect(app.texts()).toContain("Tools settings are saved in the workspace.");
  const expanded = app.layout("id:item-0")!;
  expect(expanded.height).toBeGreaterThan(first.height);
  expect(app.layout("id:item-1")!.y - expanded.y - expanded.height).toBe(8);
  await app.keyboard.press("enter");
  expect(app.accessibility("id:trigger-0")?.expanded).toBe(false);
});
