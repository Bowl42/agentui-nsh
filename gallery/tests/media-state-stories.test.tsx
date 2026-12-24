// Pins source generation state geometry, action gating and filtered viewer navigation.
import { test, expect, open } from "nsh/test";
const start = () => open("./fixtures/media-state-stories.tsx", { platform: "macos", width: 784, height: 1000 });
test("Pending reserves a square busy placeholder without image actions", async () => {
  using app = await start();
  const box = app.layout("id:pending >> role:group[Generating]")!;
  expect(box.width).toBe(240);
  expect(box.height).toBe(240);
  expect(app.accessibility("id:pending >> role:group[Generating]")?.busy).toBe(true);
  expect(app.texts()).toContain("Generating · 12s");
  expect(app.count("id:pending >> role:button")).toBe(0);
});
test("Deferred reserves the known aspect and loads only after a press", async () => {
  using app = await start();
  expect(app.texts()).toContain("Loads 0; edits 0");
  const box = app.layout("id:deferred:card:0")!;
  expect(box.width).toBe(368);
  // agentui's card holds its title under the picture: the picture keeps the known shape.
  const picture = app.layout("id:deferred:frame:0")!;
  expect(picture.width).toBe(342);
  // 342 * 9 / 16 = 192.375; at 2x Retina nsh snaps frame edges to physical half-points (192.5),
  // so the height is 192 (1x) or 192.5 (2x), within 0.5 pt of the exact ratio (rejecting 193).
  expect(Math.abs(picture.height - (picture.width * 9) / 16)).toBeLessThanOrEqual(0.5);
  // agentui's button says the size after its words: "Load image, 2.4 MB".
  await app.press("Load image, 2.4 MB");
  expect(app.texts()).toContain("Loads 1; edits 0");
});
test("DeferredThumbnails excludes pending and deferred images from viewer navigation", async () => {
  using app = await start();
  expect(app.layout("role:button[Load image, 8.1 MB]")!.width).toBeLessThanOrEqual(72);
  await app.press("Load image, 8.1 MB");
  expect(app.texts()).toContain("Loads 1; edits 0");
  await app.press("role:button[Ready image]");
  await app.waitFor("role:dialog[Ready image]");
  expect(app.shows("role:dialog[Ready image]")).toBe(true);
  expect(app.count("role:button[Next image]")).toBe(0);
  expect(app.count("role:button[Previous image]")).toBe(0);
});
test("CouldNotBeMade names the failed image and removes its actions", async () => {
  using app = await start();
  expect(app.shows("role:image[Acme failed landscape]")).toBe(true);
  // agentui's words: "This image cannot be shown".
  expect(app.shows("id:generation-error >> text:This image cannot be shown")).toBe(true);
  expect(app.count("id:generation-error >> role:button")).toBe(0);
});
test("Generated retains finished metadata and actions while pending actions stay absent", async () => {
  using app = await start();
  expect(app.texts()).toContain("Acme image model");
  expect(app.texts()).toContain("16:9");
  expect(app.texts()).toContain("Sample cost");
  await app.press("Edit image");
  expect(app.texts()).toContain("Loads 0; edits 1");
  expect(app.count("role:button[Edit second]")).toBe(0);
  expect(app.texts()).toContain("Generating · 8s");
});
