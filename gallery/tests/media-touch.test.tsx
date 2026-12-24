// Source image-touch plays use synthetic responders; iOS hardware remains unverified.
// agentui shows its image editor only to mark (onMark, marks or a highlight): without it the image
// is the viewer's own stage, so the touches land on its content (`media-viewer-content`) and its
// image is `media-viewer-image`; with it, on the editor's frame and image.
import { test, open, expect, type App } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `modules` stand-ins and synthetic `app.touch` (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
let target = "id:image-editor-frame";
let picture = "id:image-editor-image";
const ids = (mark: boolean) => {
  target = mark ? "id:image-editor-frame" : "id:media-viewer-content";
  picture = mark ? "id:image-editor-image" : "id:media-viewer-image";
};
async function tap(app: App, x: number, y: number) {
  await app.touch([
    {
      id: 1,
      actions: [{ type: "down", target, position: { x, y } }, { type: "up" }],
    },
  ]);
}
for (const mark of [false, true])
  headlessTest(`MediaViewer ${mark ? "ImageMarkTouch" : "ImageTouch"}: anchored pinch double tap and fitted swipe`, async () => {
    using app = await open("./fixtures/media-touch.tsx", {
      width: 700,
      height: 800,
      platform: "macos",
      modules: { nsh: { "Image.getSize": () => ({ width: 1600, height: 1067 }) } },
    });
    if (mark) await app.press("role:button[Markable]");
    ids(mark);
    const box = app.layout(target)!,
      initial = app.layout(picture)!,
      x = box.width / 3,
      y = box.height / 2;
    const at = (image: typeof initial) => (box.x + x - image.x) / image.width;
    await app.touch([
      {
        id: 1,
        actions: [
          { type: "down", target, position: { x: x - 50, y } },
          { type: "move", position: { x: x - 125, y } },
          { type: "up" },
        ],
      },
      {
        id: 2,
        actions: [
          { type: "down", target, position: { x: x + 50, y } },
          { type: "move", position: { x: x + 125, y } },
          { type: "up" },
        ],
      },
    ]);
    const enlarged = app.layout(picture)!;
    expect(Math.abs(enlarged.width / initial.width - 2.5) < 0.02).toBe(true);
    expect(Math.abs(at(enlarged) - at(initial)) < 0.02).toBe(true);
    await tap(app, x, y);
    await tap(app, x, y);
    expect(Math.abs(app.layout(picture)!.width - initial.width) < 1).toBe(true);
    await tap(app, x, y);
    await tap(app, x, y);
    expect(app.count("role:button[Zoom 200%]")).toBe(1);
    expect(Math.abs(at(app.layout(picture)!) - at(initial)) < 0.02).toBe(true);
    await tap(app, x, y);
    await tap(app, x, y);
    await app.touch([
      {
        id: 1,
        actions: [
          { type: "down", target, position: { x: x + 80, y } },
          { type: "move", position: { x: x - 40, y: y + 10 } },
          { type: "up" },
        ],
      },
    ]);
    expect(app.accessibility("id:navigation")!.name).toBe("1:0");
  });
headlessTest("MediaViewer ImageTouchSideButtons: repeated presses and cancelled drags never zoom or swipe", async () => {
  using app = await open("./fixtures/media-touch.tsx", {
    width: 700,
    height: 800,
    platform: "macos",
    modules: { nsh: { "Image.getSize": () => ({ width: 1600, height: 1067 }) } },
  });
  ids(false);
  const before = app.layout(picture)!.width;
  await app.press("role:button[Next image]");
  await app.press("role:button[Next image]");
  expect(app.accessibility("id:navigation")!.name).toBe("2:0");
  await app.drag("role:button[Next image]", { x: -200, y: 0 });
  expect(app.accessibility("id:navigation")!.name).toBe("2:0");
  expect(app.layout(picture)!.width).toBe(before);
  const box = app.layout(target)!;
  await tap(app, box.width / 3, box.height / 2);
  await tap(app, box.width / 3, box.height / 2);
  expect(app.layout(picture)!.width > before).toBe(true);
});
