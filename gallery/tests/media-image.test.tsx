// Source Image play checks dimensions, edge fitting, zoom status, menu actions and image keyboard keys.
// On the Rust viewer (agentui's composition): the image is agentui's stage and image
// (`media-viewer-stage`, `media-viewer-image`), not the TSX library's editor in the viewer; the
// zoom is agentui's ViewerZoom in the toolbar ("Zoom 42%"), its Fit a radio of its menu.
import { test, open, expect } from "nsh/test";
import { zoomButton } from "./viewer-zoom";
async function fixture() {
  const options = { platform: "macos" as const, width: 700, height: 800 };
  try {
    return await open("./fixtures/media-image.tsx", {
      ...options,
      modules: { nsh: { "Image.getSize": () => ({ width: 1600, height: 1067 }) } },
    });
  } catch (e) {
    if (!String(e).includes("unsupported") && !String(e).includes("ERR_NSH_TEST_UNSUPPORTED")) throw e;
    return open("./fixtures/media-image.tsx", options);
  }
}
test("MediaViewer Image: dimensions fit the edge and menu and keyboard zoom share live status", async () => {
  using app = await fixture();
  await app.press("role:button[More]");
  expect(app.texts()).toContain("1600 × 1067 · PNG · 412 KB");
  await app.keyboard.press("escape");
  const frame = app.layout("id:media-viewer-stage")!;
  expect(Math.abs(app.layout("id:media-viewer-image")!.width - frame.width) < 1).toBe(true);
  await app.press(zoomButton(app));
  expect(app.accessibility("role:menuitemradio[Fit]")!.checked).toBe("true");
  await app.press("text:Zoom in");
  expect(app.layout("id:media-viewer-image")!.width > frame.width).toBe(true);
  expect(app.accessibility(zoomButton(app))!.name.startsWith("Zoom ")).toBe(true);
  await app.press(zoomButton(app));
  await app.press("role:menuitemradio[Fit]");
  await app.press("id:media-viewer-stage");
  await app.keyboard.press("0");
  await app.keyboard.press("plus");
  expect(app.layout("id:media-viewer-image")!.width > frame.width).toBe(true);
  await app.keyboard.press("0");
  expect(Math.abs(app.layout("id:media-viewer-image")!.width - frame.width) < 1).toBe(true);
});
