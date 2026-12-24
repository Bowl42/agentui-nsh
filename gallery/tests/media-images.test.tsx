// Media image stories exercise shared native editor state, per-version edits and comparison facts.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/media-images.tsx",
  options = { platform: "macos" as const, width: 1000, height: 700 };
async function media() {
  try {
    return await open(fixture, {
      ...options,
      modules: {
        nsh: {
          "Image.prefetch": () => undefined,
          "Image.getSize": (src: string) => {
            const svg = decodeURIComponent(src);
            return {
              width: Number(/width="(\d+)"/.exec(svg)?.[1] ?? 1600),
              height: Number(/height="(\d+)"/.exec(svg)?.[1] ?? 1067),
            };
          },
        },
      },
    });
  } catch (e) {
    if (!String(e).includes("unsupported") && !String(e).includes("ERR_NSH_TEST_UNSUPPORTED")) throw e;
    return open(fixture, options);
  }
}
test("MediaViewer ImageCompare: toggle opens divider and version timestamps", async () => {
  using app = await media();
  expect(app.accessibility("role:button[Compare with the original]")!.pressed).toBe("false");
  await app.press("role:button[Compare with the original]");
  expect(app.accessibility("role:button[Compare with the original]")!.pressed).toBe("true");
  expect(app.count("role:adjustable[Before and after]")).toBe(1);
  await app.press("role:button[More]");
  expect(app.texts()).toContain("Before 11:40 · After 12:04");
});
test("MediaViewer ImageVersions: original-first radios switch image and keyboard comparison target", async () => {
  using app = await media();
  expect(app.accessibility("role:radio[Version 2]")!.checked).toBe("true");
  expect(app.count("id:image-editor-image")).toBe(1);
  expect(app.accessibility("id:image-editor-image")!.name).toBe("Latest image");
  await app.press("role:radio[Version 1]");
  expect(app.accessibility("id:image-editor-image")!.name).toBe("Middle image");
  await app.keyboard.press("right");
  expect(app.accessibility("role:radio[Version 2]")!.checked).toBe("true");
  await app.press("role:button[Compare with the original]");
  expect(app.count("role:adjustable[Before and after]")).toBe(1);
  await app.press("role:radio[Original]");
  expect(app.enabled("role:button[Compare with the original]")).toBe(false);
  expect(app.count("role:adjustable[Before and after]")).toBe(0);
});
test("MediaViewer ImageComparing: caller opens comparison without an editor or duplicate zoom", async () => {
  using app = await media();
  await app.press("role:button[comparing]");
  expect(app.count("role:adjustable[Before and after]")).toBe(1);
  expect(app.count("id:image-editor-image")).toBe(0);
  expect(app.count("role:button[Mark]")).toBe(0);
});
test("MediaViewer ImageMarkIcon: caller icon replaces the standard marking icon", async () => {
  using app = await media();
  await app.press("role:button[icon]");
  await app.waitFor("id:custom-mark-icon");
  expect(app.count("role:button[Mark]")).toBe(1);
  expect(app.count("id:custom-mark-icon")).toBe(1);
});
test("MediaViewer ImageMarks: supplied marks render in the read-only editor", async () => {
  using app = await media();
  await app.press("role:button[marks]");
  expect(app.count("id:image-editor-image")).toBe(1);
  expect(app.count("role:button[Mark]")).toBe(0);
});
test("MediaViewer ImageVersionMark: edits include selected source dimensions and version", async () => {
  using app = await media();
  await app.press("role:radio[Version 1]");
  await app.waitFor("id:image-editor-highlight");
  await app.press("role:button[Mark]");
  await app.press("role:button[Rectangle]");
  const frame = app.layout("id:image-editor-frame")!,
    image = app.layout("id:image-editor-image")!;
  await app.drag("id:image-editor-frame", { x: image.width * 0.25, y: image.height * 0.25 });
  await app.press("role:button[Edit this]");
  const result = JSON.parse(app.accessibility("id:sent")!.name);
  expect(result.version).toBe(1);
  expect(result.size).toEqual({ width: 1400, height: 1000 });
  expect(result.marks.length).toBe(1);
  await app.press("role:button[Compare with the original]");
  expect(app.count("role:button[Mark]")).toBe(0);
});

test("MediaViewer ImageNoPath: toolbar zoom and More facts leave the content flush with the foot", async () => {
  using app = await media();
  await app.press("role:button[no-path]");
  expect(app.count("id:viewer-path-group")).toBe(0);
  await app.press("role:button[More]");
  expect(app.texts()).toContain("1600 × 1067 · PNG · 412 KB");
  await app.keyboard.press("escape");
  const content = app.layout("id:viewer-content")!;
  const strip = app.layout("role:radiogroup[Versions]")!;
  // agentui's versions are the frame's footer, under its content (the TSX library put them
  // in it).
  expect(strip.y >= content.y + content.height - 1).toBe(true);
  expect(app.count("role:button[Zoom in]")).toBe(0);
});
test("MediaViewer ImageAmongOthers: side presses leave zoom unchanged and fitted arrows navigate", async () => {
  using app = await media();
  await app.press("role:button[siblings]");
  expect(app.texts()).toContain("30 / 60");
  // agentui marks only with `onMark`, or the shown version's marks or highlight: here none,
  // so the image is the viewer's own stage, not the editor (the TSX library always edited).
  const imageBefore = app.layout("id:media-viewer-image")!;
  for (let i = 0; i < 3; i++) await app.press("role:button[Next image]");
  await app.press("role:button[Previous image]");
  expect(app.accessibility("id:navigation")!.name).toBe("Next 3, previous 1");
  expect(app.layout("id:media-viewer-image")!.width).toBe(imageBefore.width);
  await app.press("id:media-viewer-stage");
  await app.keyboard.press("0");
  await app.keyboard.press("right");
  expect(app.accessibility("id:navigation")!.name).toBe("Next 4, previous 1");
  for (let i = 0; i < 4; i++) await app.keyboard.press("plus");
  await app.keyboard.press("left");
  expect(app.accessibility("id:navigation")!.name).toBe("Next 4, previous 1");
});

test("MediaViewer ImageMark: floating edit bar stays at the foot and sends source coordinates", async () => {
  using app = await media();
  await app.press("role:button[Mark]");
  const content = app.layout("id:viewer-content")!,
    bar = app.layout("id:viewer-edit-bar")!;
  expect(Math.abs(content.y + content.height - bar.y - bar.height - 12) < 1).toBe(true);
  expect(Math.abs(bar.x + bar.width / 2 - content.x - content.width / 2) < 1).toBe(true);
  expect(app.count("role:button[Move the bar]")).toBe(1);
  expect(app.count("role:button[Lasso]")).toBe(1);
  expect(app.texts()).toContain("Mark");
  await app.hover("role:button[Mark]");
  await app.wait(800);
  expect(app.texts()).toContain("Mark an area to edit");
  await app.keyboard.press("escape");
  await app.drag("id:image-editor-frame", { x: 80, y: 40 });
  await app.press("role:button[Edit this]");
  const result = JSON.parse(app.accessibility("id:sent")!.name);
  expect(result.marks.length).toBe(1);
  expect(result.size).toEqual({ width: 1600, height: 1067 });
});

test("MediaViewer opaque override and mark-as-shown geometry: no checkerboard and meaningful click zoom", async () => {
  using app = await media();
  await app.press("role:button[opaque]");
  expect(app.count("id:image-editor-checkerboard")).toBe(0);
  expect(app.count("role:button[Copy image]")).toBe(1);
  const frame = app.layout("id:image-editor-frame")!,
    image = app.layout("id:image-editor-image")!;
  expect(Math.min(Math.abs(image.width - frame.width), Math.abs(image.height - frame.height)) < 2).toBe(true);
  await app.press("id:image-editor-frame");
  const zoomed = app.layout("id:image-editor-image")!;
  expect(zoomed.width / image.width >= 1.2 - 0.02).toBe(true);
  const label = app.texts().find((text) => /^\d+%$/.test(text))!;
  await app.press(`role:button[Zoom ${label}]`);
  expect(app.accessibility(`role:menuitemradio[${label}]`)!.checked).toBe("true");
});
