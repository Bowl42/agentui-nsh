// Pins source attachment sizes, standalone lifecycle states and link-form triggers.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/attachment-layout.tsx", { width: 640, height: 1000, platform: "macos" });
test("Sizes keeps source media dimensions and media-dependent padding", async () => {
  using app = await start();
  for (const [size, mediaSize, padding] of [
    ["default", 40, 8],
    ["sm", 32, 8],
    ["xs", 28, 4],
  ] as const) {
    const card = app.layout(`id:${size}`)!;
    const media = app.layout(`id:${size}-media`)!;
    expect(media.width).toBe(mediaSize);
    expect(media.height).toBe(mediaSize);
    expect(media.x - card.x).toBe(padding + 1);
    expect(media.y - card.y).toBe(padding + 1);
  }
});
test("Vertical distinguishes media-only and content card widths", async () => {
  using app = await start();
  for (const [id, width] of [
    ["vertical-media", 96],
    ["vertical-content", 128],
  ] as const) {
    const card = app.layout(`id:${id}`)!;
    const media = app.layout(`id:${id}-box`)!;
    expect(card.width).toBe(width);
    expect(media.width).toBe(width - 18);
    expect(media.height).toBe(media.width);
  }
});
test("ContentOnly exposes a native link and sends its destination to the app", async () => {
  using app = await start();
  expect(app.count("role:link[Open Tool use guide]")).toBe(1);
  await app.press("role:link[Open Tool use guide]");
  expect(app.texts()).toContain("Opened #tool-use");
});
test("States includes idle and preserves standalone card dimensions", async () => {
  using app = await start();
  const height = app.layout("id:idle")!.height;
  for (const state of ["idle", "uploading", "processing", "error", "done"])
    expect(app.layout(`id:${state}`)!.height).toBe(height);
  for (const text of [
    "Ready to upload",
    "Uploading · 64%",
    "Processing document",
    "Upload failed. Try again.",
    "Uploaded",
  ])
    expect(app.texts()).toContain(text);
});
test("Default retains a one-point frame around the padded media", async () => {
  using app = await start();
  const card = app.layout("id:vertical-media")!;
  const media = app.layout("id:vertical-media-box")!;
  expect(media.x - card.x - 8).toBe(1);
  expect(card.x + card.width - media.x - media.width - 8).toBe(1);
  expect(media.y - card.y - 8).toBe(1);
  expect(card.y + card.height - media.y - media.height - 8).toBe(1);
});
