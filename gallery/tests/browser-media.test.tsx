// Browser source image markability and streaming updates verify the embedded native viewers.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/browser-media.tsx",
  options = { platform: "macos" as const, width: 1000, height: 700 };
async function browser() {
  try {
    return await open(fixture, {
      ...options,
      modules: { nsh: { "Image.getSize": () => ({ width: 1600, height: 900 }) } },
    });
  } catch (e) {
    if (!String(e).includes("unsupported") && !String(e).includes("ERR_NSH_TEST_UNSUPPORTED")) throw e;
    return open(fixture, options);
  }
}
test("Browser MarkImage: one source-coordinate edit returns its page and image dimensions", async () => {
  using app = await browser();
  await app.press("role:button[Mark]");
  await app.press("role:button[Rectangle]");
  await app.drag("id:image-editor-frame", { x: 100, y: 80 });
  await app.press("role:button[Edit this]");
  const sent = JSON.parse(app.accessibility("id:marked")!.name);
  expect(sent.page).toBe("screenshot");
  expect(sent.marks.length).toBe(1);
  expect(sent.size).toEqual({ width: 1600, height: 900 });
});
// Note: agentui's MediaViewer uses ViewerZoom (`id:viewer-zoom-group`) rather than the frozen
// TSX library's `id:media-zoom`.
test("Browser ImageNotMarkable: zoom remains available without marking even with an app callback", async () => {
  using app = await browser();
  await app.press("role:button[View only]");
  expect(app.count("id:viewer-zoom-group")).toBe(1);
  expect(app.count("role:button[Mark]")).toBe(0);
});
test("Browser Live: two terminal appends reach the emulator without adding history", async () => {
  using app = await browser();
  await app.press("role:button[Terminal]");
  await app.press("role:button[More output]");
  await app.press("role:button[More output]");
  await app.press("role:button[Inspect output]");
  await app.waitUntil(() => app.accessibility("id:terminal-output")!.name.includes("test 3"));
  expect(app.accessibility("id:terminal-output")!.name).toContain("test 2");
  expect(app.count("role:button[Back]")).toBe(0);
});
