// Native badge variant geometry and source AsLink keyboard semantics.
import { test, open, expect } from "nsh/test";
const variants = ["default", "secondary", "destructive", "success", "warning", "info", "outline", "ghost", "link"];
test("badge variants retain compact height and distinct status inks", async () => {
  const app = await open("fixtures/badge-variants.tsx", { platform: "macos" });
  for (const variant of variants) expect(app.layout(`id:plain-${variant}`)!.height).toBe(20);
  expect(app.spanStyle("id:plain-success >> text:success").color).not.toBe(
    app.spanStyle("id:plain-destructive >> text:destructive").color,
  );
  expect(app.spanStyle("id:plain-warning >> text:warning").color).not.toBe(
    app.spanStyle("id:plain-info >> text:info").color,
  );
  expect(app.viewStyle("id:plain-default")?.backgroundColor).not.toBe(
    app.viewStyle("id:plain-secondary")?.backgroundColor,
  );
});
test("spinner badges preserve label space in every variant", async () => {
  const app = await open("fixtures/badge-variants.tsx", { reducedMotion: true, platform: "macos" });
  expect(app.count("role:progressbar")).toBe(9);
  for (const variant of variants) {
    const badge = app.layout(`id:busy-${variant}`)!,
      label = app.layout(`text:Busy ${variant}`)!;
    expect(badge.height).toBe(20);
    expect(label.x - badge.x).toBe(21);
    expect(label.x + label.width).toBeLessThanOrEqual(badge.x + badge.width);
  }
});
test("link badges are keyboard links and open their own destination", async () => {
  const app = await open("fixtures/badge-variants.tsx", { platform: "macos" });
  expect(app.count("role:link")).toBe(4);
  for (const variant of ["default", "secondary", "destructive", "ghost"]) {
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    expect(app.texts()).toContain(`Opened: #${variant}`);
    expect(app.accessibility(`id:link-${variant}`)?.role).toBe("link");
  }
});
