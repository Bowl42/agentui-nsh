// agentui puts a dimmed Kbd after a request choice's label on a desktop ("Deny Esc"); none on touch.
import { test, open, expect } from "nsh/test";
import { supportsIos } from "./target";
// Native desktop targets reject `platform: "ios"` (nsh-testing 0.8.1).
const iosTest = (await supportsIos()) ? test : test.skip;
test("request actions show their keys after the label on macOS, named by the label alone", async () => {
  using app = await open("./fixtures/request-shortcuts.tsx", { platform: "macos", width: 700, height: 400 });
  expect(app.texts()).toContain("Esc");
  expect(app.texts()).toContain("↵");
  expect(app.accessibility("id:deny")!.name).toBe("Deny");
  expect(app.accessibility("id:allow")!.name).toBe("Allow");
  const deny = app.layout("id:deny")!;
  const esc = app.layout("text:Esc")!;
  expect(esc.x).toBeGreaterThan(app.layout("text:Deny")!.x);
  expect(esc.x + esc.width).toBeLessThanOrEqual(deny.x + deny.width);
});
iosTest("request actions show no keys on a phone", async () => {
  using app = await open("./fixtures/request-shortcuts.tsx", { platform: "ios" });
  expect(app.texts()).not.toContain("Esc");
  expect(app.count("text:Deny")).toBe(1);
});
