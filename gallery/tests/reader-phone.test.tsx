// Ports the source phone reader play against actual window geometry on headless and iOS.
import { expect, test } from "nsh/test";
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("Phone reader fills the window and keeps back search progress and outline accessible", async () => {
  using app = await openPhoneGeometry("./fixtures/reader-phone.tsx", { width: 390, height: 844 });
  const { window } = phoneMetrics(app),
    dialog = app.layout("id:reader:panel")!,
    back = app.layout("role:button[Back]")!,
    more = app.layout("role:button[More]")!;
  expect(dialog.width).toBe(window.width);
  expect(more.width).toBe(44);
  expect(back.width).toBe(44);
  expect(Math.abs(more.y - back.y)).toBeLessThan(1);
  expect(Math.abs(window.width - more.x - more.width - back.x)).toBeLessThan(1);
  expect(app.texts()).toContain("0%");
  const idleSearch = app.viewStyle("role:button[Search in message]")!.backgroundColor;
  await app.press("role:button[Search in message]");
  expect(app.viewStyle("role:button[Search in message]")!.backgroundColor).not.toBe(idleSearch);
  expect(app.count("id:conversation-find-input")).toBe(1);
  expect(app.layout("id:conversation-find-input")!.width).toBeGreaterThan(window.width - 64);
  await app.keyboard.press("a");
  expect(app.value("id:conversation-find-input")).toBe("a");
  await app.keyboard.press("backspace");
  await app.press("role:button[Outline]");
  await app.waitUntil(() => app.shows("role:navigation[On this answer]"));
  await app.press("role:navigation[On this answer] >> role:button[Next]");
  await app.waitUntil(() => app.count("role:navigation[On this answer]") === 0);
  expect(app.layout("role:header[Next]")!.clipped).toBe(false);
  expect(app.texts().some((t) => /^[1-9]\d*%$/.test(t))).toBe(true);
  await app.press("role:button[Back]");
  await app.waitUntil(() => app.count("role:dialog[Acme release notes]") === 0);
});
