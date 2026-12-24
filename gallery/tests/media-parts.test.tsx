import { expect, open, test } from "nsh/test";

const start = () => open("./fixtures/media-parts.tsx", { width: 900, height: 900, platform: "macos", reducedMotion: true });

test("Avatar badge constrains the icon to eight points", async () => {
  using app = await start();
  expect(app.layout("id:badge-icon")?.width).toBe(8);
  expect(app.layout("id:portrait >> id:avatar-ring")).toEqual(app.layout("id:portrait"));
});

test("Chip thumbnail sits four points from the leading edge", async () => {
  using app = await start();
  expect(app.layout("id:chip-thumbnail")!.x - app.layout("id:chip")!.x).toBe(4);
});

test("Uploading tiles crop their image to the full media box", async () => {
  using app = await start();
  expect(app.layout("id:attachment-image")!.width >= 60).toBe(true);
});

test("Carousel next takes the large icon button size", async () => {
  using app = await start();
  expect(app.layout("id:slide-next")?.width).toBe(36);
  expect(app.viewStyle("id:slide-next")!.backgroundColor).toBe(app.viewStyle("id:destructive-fill")!.backgroundColor);
});

test("Chart uses config labels and passes the original name to formatters", async () => {
  using app = await start();
  expect(app.texts()).toContain("Calls");
  expect(app.texts().includes("Requests")).toBe(false);
  expect(app.count("id:calls-icon")).toBe(2);
  const legend = app.layout("id:calls-legend >> id:calls-icon")!;
  const tooltip = app.layout("id:calls-tooltip >> id:calls-icon")!;
  expect([legend.width, legend.height]).toEqual([12, 12]);
  expect([tooltip.width, tooltip.height]).toEqual([10, 10]);
  expect(app.texts()).toContain("Requests (12)");
});

test("A reused tooltip row switches icons and restores its plain indicator", async () => {
  using app = await start();
  const marker = (id: string) => app.count(`id:calls-tooltip >> id:${id}`);
  const markers = () => [marker("calls-icon"), marker("jobs-icon"), marker("chart-tooltip-indicator")];
  expect(markers()).toEqual([1, 0, 0]);
  await app.press("id:change-series");
  expect(markers()).toEqual([0, 1, 0]);
  await app.press("id:change-series");
  expect(markers()).toEqual([0, 0, 1]);
  await app.press("id:change-series");
  expect(markers()).toEqual([1, 0, 0]);
});

test("Bar captions show the end of the latest long line", async () => {
  using app = await start();
  const line = app.layout("id:latest")!;
  const room = app.layout("id:captions")!;
  expect(line.x < room.x).toBe(true);
  expect(Math.abs(line.x + line.width - room.x - room.width) < 1).toBe(true);
});

test("An opaque image needs no checkerboard", async () => {
  using app = await start();
  await app.waitFor("id:media-viewer-image");
  await app.waitUntil(() => app.count("id:media-viewer-checkerboard") === 0);
  expect(app.count("id:media-viewer-checkerboard")).toBe(0);
});


test("Small avatar badges retain text and group counts scale their icons", async () => {
  using app = await start();
  expect(app.count("id:badge-text")).toBe(1);
  expect(app.layout("id:hidden-icon")?.width ?? 0).toBe(0);
  expect(app.layout("id:group-icon")?.width).toBe(12);
});

test("Carousel starts on the last slide and wraps to the first", async () => {
  using app = await start();
  await app.press("id:slide-next");
  expect(app.texts()).toContain("Selected 0");
  await app.press("id:slide-next");
  expect(app.texts()).toContain("Selected 1");
});

test("Chart resolves top-level keys and first-item labels and excludes hidden series", async () => {
  using app = await start();
  expect(app.texts()).toContain("Total Count");
  expect(app.texts()).toContain("Series Count");
  expect(app.texts().includes("Other")).toBe(false);
  expect(app.layout("id:empty-legend")?.height ?? 0).toBe(0);
});

test("Uploading media dims the image", async () => {
  using app = await start();
  expect(Math.abs(app.viewStyle("id:attachment-image")!.effectiveOpacity - 0.6)).toBeLessThan(0.001);
});

test("Translucent media retains its checkerboard and playback uses the speed formatter", async () => {
  using app = await open("./fixtures/media-alpha.tsx", { platform: "macos", width: 900, height: 900 });
  await app.waitFor("id:media-viewer-image");
  await app.waitFor("label:Rate 1");
  expect(app.count("id:media-viewer-checkerboard")).toBe(1);
});
const states = () => open("./fixtures/media-states.tsx", { platform: "macos", reducedMotion: true });

test("Default attachment triggers use half-muted hover in both faces", async () => {
  using app = await states();
  const fill = (id: string) => app.viewStyle(`id:${id}`)!.backgroundColor;
  for (const id of ["face", "native"]) {
    expect(fill(id)).not.toBe(fill("half"));
    await app.hover(`id:${id}`);
    expect(fill(id)).toBe(fill("half"));
  }
  for (const id of ["tile", "filled"]) {
    await app.hover(`id:${id}`);
    expect(fill(id)).toBe(fill("full"));
  }
  const initial = fill("passive");
  await app.hover("id:passive");
  expect(fill("passive")).toBe(initial);
});

test("Idle and completed attachment images stay opaque", async () => {
  using app = await states();
  expect(app.viewStyle("id:idle")!.effectiveOpacity).toBe(1);
  expect(app.viewStyle("id:done")!.effectiveOpacity).toBe(1);
});

test("ChipDetail yields space before the primary content", async () => {
  using app = await states();
  expect(app.layout("id:primary")!.width).toBeGreaterThan(77);
  expect(app.layout("id:detail")!.width).toBeLessThan(32);
});
