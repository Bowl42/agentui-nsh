// The frame's ZoomInToolbar reaches a TSX app's ViewerZoom in its toolbar (`zoom` slot) and not
// one in its status bar (`controls`): crate::node::provided wraps the toolbar's zoom in a
// transparent ScopeProvider component host whose .content() fill keeps the outer slot on the frame
// while giving TSX elements inside it ScopeProvider's context via Core::owner_above.
import { test, open, expect } from "nsh/test";
test("ViewerFrame zoom: the toolbar's is the percent with in and out in its menu; the status bar's has buttons", async () => {
  using app = await open("./fixtures/viewer-zoom-toolbar.tsx", { platform: "macos", width: 800, height: 600 });
  // Two percents, one in each bar; in and out as buttons only in the status bar.
  expect(app.count("role:button[Zoom 100%]")).toBe(2);
  expect(app.count("role:button[Zoom in]")).toBe(1);
  expect(app.count("role:button[Zoom out]")).toBe(1);
  const toolbar = app.layout("id:viewer-toolbar")!,
    zoomIn = app.layout("role:button[Zoom in]")!;
  expect(zoomIn.y >= toolbar.y + toolbar.height).toBe(true);
  // The toolbar's menu holds in and out (on desktop, agentui's DropdownMenuShortcut "+" is part of
  // the item's accessible name, as in dropdown-menu.test.tsx and turn-footer-stories.test.tsx).
  await app.press("id:viewer-zoom-group >> role:button[Zoom 100%]");
  expect(app.count("role:menuitem[Zoom in +]")).toBe(1);
  await app.press("role:menuitem[Zoom in +]");
  expect(app.texts()).toContain("zoom 1.25");
});
