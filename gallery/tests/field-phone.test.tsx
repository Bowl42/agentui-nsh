// Source TouchPhone: full cover, header actions and no automatic field focus.
import { test, expect } from "nsh/test";
import { openPhoneGeometry, phoneMetrics } from "./phone-geometry";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
iosTest("TouchPhone opens without field focus and saves from its header", async () => {
  const app = await openPhoneGeometry("./fixtures/field-phone.tsx", { width: 390, height: 844 });
  const { window, safe } = phoneMetrics(app);
  await app.press("id:rename");
  await app.waitFor("id:name");
  const page = app.layout("id:cover-page:content")!;
  expect([page.x, page.y, page.width, page.height]).toEqual([
    safe.left,
    safe.top,
    window.width - safe.left - safe.right,
    window.height - safe.top - safe.bottom,
  ]);
  expect(app.layout("Cancel")!.x < app.layout("Save")!.x).toBe(true);
  expect(app.shows("Field not focused")).toBe(true);
  await app.clear("id:name");
  await app.type("id:name", "Updated release notes");
  await app.press("Save");
  await app.waitFor("Updated release notes");
});
