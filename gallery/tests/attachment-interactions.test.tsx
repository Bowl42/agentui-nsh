// Verifies tile keyboard ownership, trigger restoration and scrolling action access.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/attachment-interactions.tsx", { platform: "macos", width: 640, height: 700 });
test("TileRemoveByKeyboard moves focus to the next surviving screenshot", async () => {
  using app = await start();
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.count("role:button[Screenshot 1.png]")).toBe(0);
  expect(app.texts()).toContain("Focused Screenshot 2.png");
  await app.keyboard.press("enter");
  expect(app.count("role:dialog[Screenshot 2.png]")).toBe(1);
});
test("Triggers removes restores and returns Escape focus to the preview trigger", async () => {
  using app = await start();
  await app.press("Remove guide");
  await app.press("Restore attachment");
  expect(app.count("role:link[Open guide]")).toBe(1);
  await app.press("role:button[Screenshot 1.png]");
  expect(app.count("role:dialog[Screenshot 1.png]")).toBe(1);
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:dialog") == 0);
  await app.keyboard.press("enter");
  expect(app.count("role:dialog[Screenshot 1.png]")).toBe(1);
});
test("Tiles keeps edge-to-edge media inside the one-point frame", async () => {
  using app = await start();
  const tile = app.layout("id:tile-1")!;
  const media = app.layout("id:picture-1")!;
  expect([tile.width, tile.height]).toEqual([64, 64]);
  expect([media.width, media.height, media.x - tile.x, media.y - tile.y]).toEqual([62, 62, 1, 1]);
  expect(app.viewStyle("id:actions-1")!.opacity).toBe(0);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:actions-1")!.opacity).toBe(1);
  expect(app.layout("id:tile-6")!.x).toBeGreaterThan(app.layout("id:tiles")!.width);
});
test("ScrollableGroup reaches the final download action by keyboard", async () => {
  using app = await start();
  for (let i = 0; i < 15; i++) await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Downloaded Report 3.pdf");
  const action = app.layout("role:button[Download Report 3.pdf]")!;
  const viewport = app.layout("id:files")!;
  expect(action.x).toBeGreaterThanOrEqual(viewport.x);
  expect(action.x + action.width).toBeLessThanOrEqual(viewport.x + viewport.width);
});
