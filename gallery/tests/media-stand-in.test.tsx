// Source stand-in plays hold decoding to verify dimensions, layering and marking readiness.
// agentui shows its image editor only to mark (onMark, marks or a highlight): without it the image
// is the viewer's own stage (`media-viewer-*` ids); with it, the editor's (`image-editor-*`).
// The decoded half needs the image to load: nsh 0.8.1's headless runner loads no image and fails
// every image-size request from Rust, so it stays a known failure (parity/media-viewer.json).
import { test, open, expect } from "nsh/test";
const ids = (mark: boolean) => (mark ? "image-editor" : "media-viewer");
const frameOf = (mark: boolean) => (mark ? "id:image-editor-frame" : "id:media-viewer-stage");
for (const mark of [false, true]) {
  const name = mark ? "ImageMarkStandIn" : "ImageStandIn";
  const fixture = mark ? "./fixtures/media-mark-stand-in.tsx" : "./fixtures/media-stand-in.tsx";
  const options = { width: 700, height: 800, platform: "macos" as const, clock: {} };
  test(`MediaViewer ${name}: layered stand-ins keep geometry while loading`, async () => {
    using app = await open(fixture, options);
    const frame = app.layout(frameOf(mark))!,
      image = app.layout(`id:${ids(mark)}-image`)!;
    expect(Math.abs(image.width - frame.width) < 1).toBe(true);
    expect(app.count(`id:${ids(mark)}-stand-in:0`)).toBe(1);
    expect(app.count(`id:${ids(mark)}-stand-in:1`)).toBe(1);
    expect(app.count("role:button[Mark]")).toBe(0);
    expect(app.count("role:progressbar")).toBe(0);
    await app.press("role:button[Back]");
    expect(app.accessibility("id:back-count")!.name).toBe("1");
    await app.press("role:button[More]");
    expect(app.texts()).toContain("1600 × 1067 · PNG · 412 KB");
    await app.keyboard.press("escape");
  });
  test(`MediaViewer ${name}: stand-ins leave once decoded, geometry kept`, async () => {
    using app = await open(fixture, options);
    const image = app.layout(`id:${ids(mark)}-image`)!;
    await app.press("role:button[Finish decode]");
    await app.waitUntil(() => app.count(`id:${ids(mark)}-stand-in:0`) === 0);
    expect(app.count(`id:${ids(mark)}-stand-in:0`)).toBe(0);
    expect(app.count(`id:${ids(mark)}-stand-in:1`)).toBe(0);
    const decoded = app.layout(`id:${ids(mark)}-image`)!;
    expect(Math.abs(decoded.width - image.width) < 1).toBe(true);
    expect(Math.abs(decoded.height - image.height) < 1).toBe(true);
    expect(app.viewStyle(`id:${ids(mark)}-image`)!.opacity).toBe(1);
    if (mark) expect(app.count("role:button[Mark]")).toBe(1);
  });
}
