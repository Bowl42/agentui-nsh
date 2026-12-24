// Device: viewport dimensions, persistent scheme switch, scaled bezel, and menu-scoped rotation.
import { test, open, expect } from "nsh/test";
test("BrowserWeb Device: presets fit the stage and rotation preserves the native page", async () => {
  using app = await open("./fixtures/browser-device.tsx", { platform: "macos", width: 560, height: 700 });
  expect(app.accessibility("role:button[Console]")!.disabled).toBe(true);
  await app.press("role:button[Viewport]");
  expect(app.layout("role:menu")!.width).toBe(240);
  expect(app.accessibility("role:menuitemradio[Fill the panel]")!.checked).toBe("true");
  await app.press("role:switch[Dark color scheme]");
  expect(app.accessibility("role:switch[Dark color scheme]")!.checked).toBe("true");
  expect(app.count("role:menu")).toBe(1);
  expect(app.accessibility("id:viewport-state")!.name).toContain('"dark":true');
  await app.press("role:switch[Dark color scheme]");
  await app.keyboard.press("escape");
  await app.press("role:button[Viewport]");
  await app.press("role:menuitemradio[Phone]");
  expect(app.count("role:menu")).toBe(0);
  expect(app.accessibility("id:browser-device-size")!.name).toMatch(/^390 × 844 · \d+%$/);
  const stage = app.layout("id:browser-web-stage")!,
    device = app.layout("id:browser-device")!,
    size = app.layout("id:browser-device-size")!;
  expect(device.height <= stage.height).toBe(true);
  expect(size.height).toBe(24);
  expect(size.y >= stage.y).toBe(true);
  expect(size.y + size.height <= stage.y + stage.height).toBe(true);
  for (const expected of ["844 × 390", "390 × 844"]) {
    await app.press("role:button[Viewport]");
    await app.press("role:menuitem[Rotate]");
    expect(app.accessibility("id:browser-device-size")!.name).toContain(expected);
  }
  await app.press("role:button[Viewport]");
  await app.keyboard.press("r");
  expect(app.accessibility("id:browser-device-size")!.name).toContain("844 × 390");
});
