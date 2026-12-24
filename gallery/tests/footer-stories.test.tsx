// Verifies keyboard reveal without layout shifts and source menu widths.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/footer-stories.tsx", { platform: "macos", width: 900, height: 700 });
test("FooterOnHover keeps facts and space while keyboard focus reveals actions", async () => {
  using app = await start();
  expect(app.viewStyle("id:footer:actions")!.effectiveOpacity).toBe(0);
  expect(app.texts()).toContain("Acme model");
  expect(app.layout("id:footer")!.height).toBe(32);
  const top = app.layout("id:next")!.y;
  await app.keyboard.press("tab");
  await app.waitUntil(() => app.viewStyle("id:footer:actions")!.effectiveOpacity === 1);
  expect(app.layout("id:footer")!.height).toBe(32);
  expect(app.layout("id:next")!.y).toBe(top);
});
test("FooterRetry retains a 24-point chevron and a 288-point menu", async () => {
  using app = await start();
  await app.keyboard.press("tab");
  expect(app.layout("role:button[More ways to retry]")!.width).toBe(24);
  await app.press("role:button[More ways to retry]");
  await app.waitFor("role:menu");
  expect(app.layout("role:menu")!.width).toBe(288);
});
test("FooterMore presents a 256-point menu with inset items", async () => {
  using app = await start();
  await app.keyboard.press("tab");
  await app.press("role:button[More]");
  await app.waitFor("role:menu");
  const menu = app.layout("role:menu")!;
  const item = app.layout("role:menuitem[Hide this turn]")!;
  expect(menu.width).toBe(256);
  expect(item.x - menu.x).toBe(4);
});

test("FooterPhone compact width retains three 40-point actions and the final fact", async () => {
  using app = await open("./fixtures/footer-stories.tsx", { platform: "macos", width: 422, height: 700 });
  await app.keyboard.press("tab");
  for (const name of ["Copy answer", "Retry", "More"]) {
    const box = app.layout(`role:button[${name}]`)!;
    expect(box.height).toBeGreaterThanOrEqual(40);
    expect(box.width).toBeGreaterThanOrEqual(40);
  }
  expect(app.count("role:button[Branch from here]")).toBe(0);
  expect(app.count("role:button[More ways to retry]")).toBe(0);
  expect(app.texts()).not.toContain("Acme model");
  expect(app.layout("role:button[12:04]")!.height).toBeGreaterThanOrEqual(40);
});
