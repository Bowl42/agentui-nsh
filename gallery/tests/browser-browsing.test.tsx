// Browsing: the address and web tools share one row directly above the native page.
// Note: agentui's BrowserAddressStatus renders the Running dot only when `running` is explicitly
// `true` (showing the page's icon when omitted).
import { test, open, expect } from "nsh/test";
test("BrowserWeb Browsing: one toolbar contains address web tools and external browser action", async () => {
  using app = await open("./fixtures/browser-browsing.tsx", { platform: "macos", width: 900, height: 700 });
  expect(app.value("id:browser-address")).toBe("https://example.com/pricing");
  expect(app.count("role:image[Running]")).toBe(0);
  expect(app.count("role:tab[Changes 3]")).toBe(1);
  for (const name of ["Point at an element", "Viewport", "Console, 2 errors", "More"])
    expect(app.count(`role:button[${name}]`)).toBe(1);
  const toolbar = app.layout("id:browser-web-toolbar")!,
    stage = app.layout("id:browser-web-stage")!;
  expect(stage.y).toBe(toolbar.y + toolbar.height);
  expect(stage.width).toBe(toolbar.width);
  expect(app.count("role:toolbar")).toBe(1);
  await app.press("role:button[More]");
  expect(app.accessibility("role:menuitem[Open in a new window]")!.disabled).toBe(false);
  await app.keyboard.press("escape");
  expect(app.count("role:menu")).toBe(0);
});
