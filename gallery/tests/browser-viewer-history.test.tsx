// ViewerHistory: the selected tile survives image navigation and history stays inside the viewer toolbar.
// Note: agentui's ViewerFrame renders `id:viewer-toolbar` inside `role:region[name]` rather than
// the frozen TSX library's `role:toolbar[name]`.
import { test, open, expect } from "nsh/test";
test("Browser ViewerHistory: image navigation restores its selected tile without duplicate title chrome", async () => {
  using app = await open("./fixtures/browser-viewer-history.tsx", { platform: "macos", width: 900, height: 760 });
  await app.press("role:option[hero.png]");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:tab[hero.png]")!.selected).toBe(true);
  expect(app.count("role:navigation")).toBe(0);
  expect(app.count("role:button[Forward]")).toBe(0);
  expect(app.count("role:region[hero.png] >> id:viewer-toolbar >> role:button[Back]")).toBe(1);
  await app.press("role:button[Back]");
  expect(app.accessibility("role:option[hero.png]")!.selected).toBe(true);
  expect(app.count("role:button[Back]")).toBe(0);
  await app.press("role:button[Forward]");
  expect(app.accessibility("role:tab[hero.png]")!.selected).toBe(true);
  expect(app.count("role:region[hero.png] >> id:viewer-toolbar >> role:button[Back]")).toBe(1);
});
