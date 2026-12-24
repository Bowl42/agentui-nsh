// Real gallery content keeps phone widths and an editable tools area, with disabled input semantics.
import { test, expect } from "nsh/test";
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("phone composer demos fill the available width and tools retain a usable editor", async () => {
  const app = await openPhoneGeometry("./fixtures/composer-gallery-phone.tsx", { width: 402, height: 874 });
  const { window } = phoneMetrics(app);
  const compact = app.layout("id:composer >> nth=0")!;
  expect(compact.width).toBe(window.width - 32);
  expect(app.layout("id:composer >> nth=1")!.width).toBe(compact.width);
  await app.scroll("id:composer-gallery-scroll", 500);
  // A trailing space commits the iOS input method's marked word before Send.
  await app.type("id:tools-composer:editor", "A useful prompt ");
  expect(app.value("id:tools-composer:editor")).toBe("A useful prompt ");
  await app.press("id:tools-composer >> label:Send");
  await app.waitUntil(() => app.value("id:tools-composer:editor") === "");
  expect(app.accessibility("id:disabled-composer:editor")?.disabled).toBe(true);
  expect(app.value("id:disabled-composer:editor")).toBe("");
});
