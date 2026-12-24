// Source image editor stories exercise zoom, undoable marking, caller failure, labels and view-only mode.
import { test, open, expect } from "nsh/test";
import { markBounds } from "../../src/components/image-editor";
async function editor() {
  const options = { width: 900, height: 700, platform: "macos" as const };
  try {
    return await open("./fixtures/image-editor.tsx", {
      ...options,
      modules: {
        nsh: {
          "Image.getSize": (src: string) => {
            if (src.endsWith("AAAA")) throw new Error("Invalid image");
            return { width: 1600, height: 900 };
          },
        },
      },
    });
  } catch (e) {
    if (!String(e).includes("unsupported") && !String(e).includes("ERR_NSH_TEST_UNSUPPORTED")) throw e;
    return open("./fixtures/image-editor.tsx", options);
  }
}

test("ImageEditor Images: mark bounds include brush radius and clamp to image", () => {
  expect(
    markBounds(
      [
        { kind: "rect", x: 20, y: 20, width: 60, height: 40 },
        { kind: "brush", points: [{ x: 300, y: 150 }], size: 20 },
      ],
      { width: 400, height: 200 },
    ),
  ).toEqual({ x: 20, y: 20, width: 290, height: 140 });
  expect(markBounds([], { width: 400, height: 200 })).toEqual({ x: 0, y: 0, width: 0, height: 0 });
});
test("ImageEditor Zoom and ViewOnly: fit actual size buttons and caller actions", async () => {
  const app = await editor();
  await app.press("role:button[Actual size]");
  expect(app.texts()).toContain("100%");
  await app.press("role:button[Zoom in]");
  expect(app.texts()).toContain("125%");
  await app.press("role:button[Zoom out]");
  expect(app.texts()).toContain("100%");
  await app.press("role:button[Fit to the frame]");
  await app.press("role:button[View only]");
  expect(app.count("role:button[Mark]")).toBe(0);
  await app.press("role:button[Download]");
  expect(app.texts()).toContain("Download requested");
});
test("ImageEditor Mark: rectangle undo clear and caller coordinates", async () => {
  const app = await editor();
  await app.press("role:button[Mark]");
  await app.press("role:button[Rectangle]");
  const image = app.layout("id:image-editor-image")!;
  const expectedWidth = (80 * 1600) / image.width,
    expectedHeight = (40 * 900) / image.height;
  await app.drag("id:image-editor-frame", { x: 80, y: 40 });
  await app.press("role:button[Clear marks]");
  expect(app.count("role:button[Edit this]")).toBe(0);
  await app.press("role:button[Undo]");
  await app.press("role:button[Edit this]");
  await app.wait(300);
  expect(app.texts()).toContain("Sent: 1");
  expect(app.texts().join(" ")).toContain('"kind":"rect"');
  expect(app.texts().join(" ")).toContain('"size":{"width":1600,"height":900}');
  const sent = JSON.parse(app.texts().find((t) => t.startsWith('{"marks":'))!);
  expect(Math.abs(sent.marks[0].width - expectedWidth) <= 2).toBe(true);
  expect(Math.abs(sent.marks[0].height - expectedHeight) <= 2).toBe(true);
  expect(app.count("role:button[Rectangle]")).toBe(0);
});
test("ImageEditor MarkFails and MarkFailsSilently: busy action retains marks on failure", async () => {
  const app = await editor();
  await app.press("role:button[Action fails]");
  await app.press("role:button[Mark]");
  await app.drag("id:image-editor-frame", { x: 80, y: 40 });
  await app.press("role:button[Edit this]");
  expect(app.enabled("role:button[Preparing…]")).toBe(false);
  await app.wait(300);
  expect(app.texts()).toContain("The edit could not be prepared. Try again in a minute.");
  await app.press("role:button[Silent failure]");
  await app.press("role:button[Edit this]");
  await app.wait(300);
  expect(app.texts()).toContain("Could not prepare the edit. Try again.");
});
// agentui tests Labels and MarkNarrow as separate stories (src/stories/image-editor.stories.tsx, af666c4):
// Labels verifies translated controls; MarkNarrow verifies the default-label narrow toolbar fits on one row.
test("ImageEditor Labels and MarkNarrow: translated controls and narrow marking row", async () => {
  const app = await editor();
  await app.press("role:button[Custom labels]");
  expect(app.count("role:button[Enlarge]")).toBe(1);
  expect(app.count("role:button[Select area]")).toBe(1);
  expect(app.count("role:group[Picture]")).toBe(1);
  await app.press("role:button[Editable]");
  await app.press("role:button[Narrow frame]");
  await app.press("role:button[Mark]");
  expect(app.count("role:button[Zoom in]")).toBe(0);
  const bar = app.layout("role:group[Image]")!;
  expect(bar.width <= 360).toBe(true);
  expect(bar.height <= 40).toBe(true);
});

test("ImageEditor Failed: centered explanation keeps caller actions", async () => {
  const app = await editor();
  await app.press("role:button[Broken image]");
  await app.waitFor("text:This image cannot be shown");
  expect(app.texts()).toContain("A circle on gray");
  expect(app.count("role:button[Download]")).toBe(1);
});

test("ImageEditor keyboard: zoom keys and undoable Escape clearing", async () => {
  const app = await editor();
  for (let i = 0; i < 9; i++) await app.keyboard.press("tab");
  await app.keyboard.press("1");
  expect(app.texts()).toContain("100%");
  await app.keyboard.press("plus");
  expect(app.texts()).toContain("125%");
  await app.keyboard.press("0");
  await app.press("role:button[Mark]");
  await app.drag("id:image-editor-frame", { x: 80, y: 40 });
  await app.keyboard.press("escape");
  expect(app.count("role:button[Edit this]")).toBe(0);
  await app.keyboard.press("ctrl+z");
  expect(app.count("role:button[Edit this]")).toBe(1);
  await app.keyboard.press("escape");
  await app.keyboard.press("escape");
  expect(app.count("role:button[Rectangle]")).toBe(0);
});

test("ImageEditor Mark: horizontal rectangle slips are ignored", async () => {
  const app = await editor();
  await app.press("role:button[Mark]");
  await app.press("role:button[Rectangle]");
  await app.drag("id:image-editor-frame", { x: 80, y: 0 });
  expect(app.count("role:button[Edit this]")).toBe(0);
});

test("ImageEditor Mark: lasso and brush strokes preserve source points and undo independently", async () => {
  using app = await editor();
  await app.press("role:button[Mark]");
  await app.press("role:button[Rectangle]");
  await app.drag("id:image-editor-frame", { x: 80, y: 40 });
  await app.press("role:button[Lasso]");
  await app.drag("id:image-editor-frame", { x: -100, y: -60 });
  await app.press("role:button[Brush ([ and ] change its width)]");
  await app.drag("id:image-editor-frame", { x: 100, y: 0 });
  await app.press("role:button[Undo]");
  await app.press("role:button[Edit this]");
  await app.wait(300);
  const sent = JSON.parse(app.texts().find((text) => text.startsWith('{"marks":'))!);
  expect(sent.marks.length).toBe(2);
  expect(sent.marks[0].kind).toBe("rect");
  expect(sent.marks[1].kind).toBe("lasso");
  expect(sent.marks[1].points.length >= 4).toBe(true);
  expect(sent.size).toEqual({ width: 1600, height: 900 });
  expect(app.count("role:button[Lasso]")).toBe(0);
  for (const point of sent.marks[1].points) {
    expect(point.x >= 0 && point.x <= 1600 && point.y >= 0 && point.y <= 900).toBe(true);
  }
});

test("ImageEditor Move: dragging pans without zoom and a tiny pointer movement advances zoom", async () => {
  using app = await editor();
  await app.press("role:button[Actual size]");
  await app.waitUntil(() => app.texts().includes("100%"));
  const before = app.layout("id:image-editor-image")!;
  await app.drag("id:image-editor-frame", { x: -80, y: -60 });
  await app.waitUntil(() => Math.abs(app.layout("id:image-editor-image")!.x - before.x + 80) < 2);
  const moved = app.layout("id:image-editor-image")!;
  expect(Math.abs(moved.x - before.x + 80) < 2).toBe(true);
  expect(Math.abs(moved.y - before.y + 60) < 2).toBe(true);
  expect(app.texts()).toContain("100%");
  await app.drag("id:image-editor-frame", { x: 2, y: 1 });
  await app.waitUntil(() => app.texts().includes("125%"));
  expect(app.texts()).toContain("125%");
});
