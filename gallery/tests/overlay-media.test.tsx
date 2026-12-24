// Overlay source plays exercise the editor beneath sibling controls and its shared zoom menu.
// The overlay and viewer are the Rust ones (agentui's): its zoom is the dock's "Zoom N%" button
// (agentui's ZoomMenu presses it by that name), the sides are "Next image" / "Previous image", the
// dock is `viewer-dock` with the marking island (`viewer-edits-group`) and the rest
// (`viewer-dock-tools`), the title row the frame's `viewer-toolbar`, its facts text after the name.
import { test, open, expect } from "nsh/test";
import { zoomButton } from "./viewer-zoom";
const options = { platform: "macos" as const, width: 1000, height: 700 };
async function fixture() {
  try {
    return await open("./fixtures/overlay-media.tsx", {
      ...options,
      modules: { nsh: { "Image.getSize": () => ({ width: 1600, height: 900 }) } },
    });
  } catch (e) {
    if (!String(e).includes("unsupported") && !String(e).includes("ERR_NSH_TEST_UNSUPPORTED")) throw e;
    return open("./fixtures/overlay-media.tsx", options);
  }
}
test("ViewerOverlay ZoomMenu: Fit is selected initially and 200 percent updates the image toolbar", async () => {
  using app = await fixture();
  await app.press(zoomButton(app));
  expect(app.accessibility("role:menuitemradio[Fit]")!.checked).toBe("true");
  await app.press("role:menuitemradio[200%]");
  expect(app.count("role:button[Zoom 200%]")).toBe(1);
  expect(app.count("role:button[Fit]")).toBe(0);
});
test("ViewerOverlay NextOverMarking: sibling navigation stays above marking and disables at the end", async () => {
  using app = await fixture();
  await app.press("role:button[Mark]");
  await app.hover("id:viewer-overlay-stage");
  await app.press("role:button[Next image]");
  expect(app.count("role:dialog[Second]")).toBe(1);
  await app.press("role:button[Next image]");
  expect(app.count("role:dialog[Third]")).toBe(1);
  expect(app.enabled("role:button[Next image]")).toBe(false);
  // agentui's end: the disabled Next is still what a press there reaches, not the image under it
  // (which would mark). nsh's runner presses a view by name, not by a point, so it presses the
  // disabled Next itself: refused as disabled, and nothing reached the image.
  let refused = false;
  try {
    await app.press("role:button[Next image]");
  } catch (error) {
    refused = String(error).includes("is disabled");
  }
  expect(refused).toBe(true);
  expect(app.enabled("role:button[Edit this]")).toBe(false);
});
// agentui's ArrowsOnHover: the sides show while the mouse is over the stage (its `group/stage`,
// which holds the viewer and its title row, Close included) or one has the focus; the strip of
// items is outside it.
test("ViewerOverlay ArrowsOnHover: mouse exit hides siblings and keyboard focus reveals them", async () => {
  using app = await fixture();
  expect(app.viewStyle("role:button[Next image]")!.effectiveOpacity).toBe(0);
  await app.hover("id:viewer-overlay-stage");
  expect(app.viewStyle("role:button[Next image]")!.effectiveOpacity).toBe(1);
  await app.hover("role:button[Close]");
  expect(app.viewStyle("role:button[Next image]")!.effectiveOpacity).toBe(1);
  await app.hover("role:button[Second]");
  expect(app.viewStyle("role:button[Next image]")!.effectiveOpacity).toBe(0);
  for (let i = 0; i < 20 && app.viewStyle("role:button[Next image]")!.effectiveOpacity === 0; i++)
    await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Next image]")!.effectiveOpacity).toBe(1);
});

test("ViewerOverlay MarkInDock: mark tools clear and send stay in the centered island", async () => {
  using app = await fixture();
  const dock = app.layout("id:viewer-dock")!,
    mark = app.layout("role:button[Mark]")!;
  expect(app.layout("id:viewer-edits-group")!.y).toBe(app.layout("id:viewer-dock-tools")!.y);
  expect(mark.y >= dock.y && mark.y + mark.height <= dock.y + dock.height).toBe(true);
  expect(app.count("role:button[Lasso]")).toBe(0);
  await app.press("role:button[Mark]");
  expect(app.accessibility("role:button[Mark]")!.pressed).toBe("true");
  expect(app.enabled("role:button[Clear marks]")).toBe(false);
  expect(app.enabled("role:button[Edit this]")).toBe(false);
  expect(app.layout("role:button[Lasso]")!.x > app.layout("role:button[Mark]")!.x).toBe(true);
  expect(app.layout("role:button[Edit this]")!.x > app.layout("role:button[Clear marks]")!.x).toBe(true);
  await app.press("role:button[Mark]");
  expect(app.count("role:button[Lasso]")).toBe(0);
});
test("ViewerOverlay Versions: title-row menu replaces the radio strip and selects Original", async () => {
  using app = await fixture();
  expect(app.count("role:radiogroup[Versions]")).toBe(0);
  const row = app.layout("id:viewer-toolbar")!,
    versions = app.layout("role:button[Versions, Version 1]")!;
  expect(versions.y >= row.y && versions.y + versions.height <= row.y + row.height).toBe(true);
  await app.press("role:button[Versions, Version 1]");
  await app.press("role:menuitemradio[Original]");
  expect(app.count("role:button[Versions, Original]")).toBe(1);
  expect(app.texts()).toContain("1600 × 900 · PNG");
});
