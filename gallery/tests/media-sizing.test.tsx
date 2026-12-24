// Pins native size constraints and source onOpen ownership without opening a second viewer.
import { test, expect, open } from "nsh/test";
import { isHeadless } from "./target";
const start = () => open("./fixtures/media-sizing.tsx", { platform: "macos", width: 784, height: 1000 });
test("Single keeps its known wide aspect and does not upscale a small source", async () => {
  using app = await start();
  const box = app.layout("role:button[Acme wide image]")!;
  expect(box.width).toBe(342);
  // 342 * 9 / 16 = 192.375; at 2x Retina nsh snaps frame edges to physical half-points (192.5),
  // so the height is 192 (1x) or 192.5 (2x), within 0.5 pt of the exact ratio (rejecting 193).
  expect(Math.abs(box.height - (box.width * 9) / 16)).toBeLessThanOrEqual(0.5);
  const small = app.layout("role:button[Small image]")!;
  expect(small.width).toBe(64);
  expect(small.height).toBe(36);
});
test("SingleNarrow recomputes image height when its parent constrains width", async () => {
  using app = await start();
  const box = app.layout("role:button[Narrow image]")!;
  expect(box.width).toBe(134);
  expect(Math.abs(box.height - (box.width * 9) / 16)).toBeLessThan(1);
});
test("NaturalSize adopts the loaded image dimensions", async () => {
  if (await isHeadless()) {
    console.log("SKIP: headless Image does not deliver decoded natural dimensions; verified on macOS.");
    return;
  }
  using app = await start();
  await app.waitUntil(() => app.layout("role:button[Natural image]")?.width === 160);
  const box = app.layout("role:button[Natural image]")!;
  expect(box.height).toBe(90);
});
test("Open sends the exact item and index to the caller without a dialog", async () => {
  using app = await start();
  await app.press("Sample 2");
  expect(app.texts()).toContain("Opened true 2 Sample 2");
  expect(app.count("role:dialog")).toBe(0);
});
test("Single aligns viewer actions and returns keyboard focus to its thumbnail", async () => {
  using app = await start();
  await app.press("role:button[Acme wide image]");
  await app.waitFor("role:dialog[Acme wide image]");
  const close = app.layout("role:button[Close]")!;
  // agentui's: every single image's card has Copy image and Open in new tab, so the viewer's are
  // read in the dialog; the link is agentui's "Open in new tab".
  for (const selector of ["role:dialog >> role:button[Copy image]", "role:dialog >> role:link[Open in new tab]"]) {
    const box = app.layout(selector)!;
    expect(Math.abs(box.y + box.height / 2 - close.y - close.height / 2)).toBeLessThan(1);
  }
  expect(app.count("role:button[Next image]")).toBe(0);
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:dialog") === 0);
  await app.wait(50);
  await app.keyboard.press("enter");
  await app.waitFor("role:dialog[Acme wide image]");
});
test("ViewerKnownSize fits the declared dimensions without adopting the smaller decoded file", async () => {
  using app = await start();
  await app.press("role:button[Acme wide image]");
  await app.waitFor("id:gallery-viewer-image");
  const box = app.layout("id:gallery-viewer-image")!;
  // agentui's: the dialog is the window less 2rem (752), its content less its 1rem padding (720),
  // the image min(1600, 100%, 75vh × 16/9).
  expect(box.width).toBe(720);
  expect(Math.abs(box.width / box.height - 16 / 9)).toBeLessThan(0.02);
  await app.wait(200);
  expect(app.layout("id:gallery-viewer-image")!.width).toBe(720);
});

test("ImageOwnHeight keeps the image at its own ratio when card content is taller", async () => {
  using app = await start();
  const image = app.layout("id:own-height >> id:gallery-thumbnail-image")!,
    card = app.layout("id:own-height:card:0")!;
  expect(image.width).toBe(342);
  expect(Math.abs(image.height - (342 * 9) / 16)).toBeLessThan(1);
  expect(card.height).toBeGreaterThan(384);
});
