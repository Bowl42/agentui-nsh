// macOS draws any backdrop blur as one heavy material that hides the page, so
// modal backdrops there are the overlay tint alone; elsewhere agentui's light blur.
// The blur radius distinction (None on macOS vs Some(4pt) on iOS) is asserted on
// MountItem::Style in crates/agentui/tests/ui_primitives.rs::modal_backdrop_skips_blur_on_macos_and_keeps_it_on_ios.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets cannot open both macOS and iOS in one test (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("modal backdrops render the overlay tint on macOS and iOS", async () => {
  using mac = await open("./fixtures/backdrop-tint.tsx", { platform: "macos" });
  expect(mac.viewStyle("id:dlg:backdrop")?.backgroundColor).toBeTruthy();
  using phone = await open("./fixtures/backdrop-tint.tsx", { platform: "ios" });
  expect(phone.viewStyle("id:dlg:backdrop")?.backgroundColor).toBeTruthy();
});
