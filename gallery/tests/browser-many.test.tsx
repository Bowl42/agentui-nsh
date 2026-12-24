// Active tabs clear the masked edges on first layout and subsequent caller selection.
import { test, open, expect } from "nsh/test";
import { openPhoneGeometry } from "./phone-geometry";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
test("Browser ManyTabs: selected tabs reveal inside both scrolling edges", async () => {
  using app = await open("./fixtures/browser-many.tsx", { platform: "macos", width: 360, height: 500 });
  for (const [action, title] of [
    ["Middle", "Document 5"],
    ["Last", "Document 9"],
    ["First", "Document 1"],
  ]) {
    await app.press(`role:button[${action}]`);
    await app.wait(100);
    const viewport = app.layout("id:browser-tab-scroll")!,
      tab = app.layout(`role:tab[${title}]`)!;
    expect(tab.x >= viewport.x + (action === "First" ? 0 : 32) - 1).toBe(true);
    expect(tab.x + tab.width <= viewport.x + viewport.width - (action === "Last" ? 0 : 32) + 1).toBe(true);
    expect(app.accessibility(`role:tab[${title}]`)!.selected).toBe(true);
  }
});

iosTest("Browser ManyTabs phone close target extends fourteen points beyond its icon button", async () => {
  using app = await openPhoneGeometry("./fixtures/browser-many.tsx", { width: 390, height: 700 });
  await app.wait(100);
  const close = app.layout("role:button[Close Document 5]")!;
  expect(close.width + 28 >= 44).toBe(true);
  await app.press("role:button[Close Document 5]", { position: { x: -10, y: close.height / 2 } });
  expect(app.count("role:tab[Document 5]")).toBe(0);
});
