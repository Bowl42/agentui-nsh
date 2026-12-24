// Measures source approval, compact-row and phone action layouts.
import { expect, open, test } from "nsh/test";
import { openPhone } from "./phone";
import { isHeadless } from "./target";
test("Approve exposes its description and command well and honors caller Escape", async () => {
  using app = await open("./fixtures/request-geometry.tsx", { platform: "macos", width: 700, height: 800 });
  expect(app.accessibility("id:approve")?.description).toBe("This action cannot be undone.");
  expect(app.spanStyle("text:This action cannot be undone.").fontSize).toBe(13);
  expect(app.layout("id:command")!.height).toBe(38);
  await app.press("Allow once");
  expect(app.texts()).toContain("once");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("deny");
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/request-approval-${scheme}.png`);
    }
});
test("OneRow centers both compact titles and actions with a 16 point trailing inset", async () => {
  using app = await open("./fixtures/request-geometry.tsx", { platform: "macos", width: 700, height: 800 });
  for (const id of ["compact", "narrow"]) {
    const card = app.layout(`id:${id}`)!,
      title = app.layout(`id:${id} >> text:Working in another app`)!,
      action = app.layout(`id:${id} >> role:button[Take over]`)!;
    expect(card.height).toBe(44);
    expect(action.height).toBe(28);
    expect(Math.abs(title.y + title.height / 2 - action.y - action.height / 2)).toBeLessThanOrEqual(1);
    expect(card.x + card.width - action.x - action.width).toBe(16);
    expect(app.shows(`id:${id}:collapse`)).toBe(false);
    expect(app.shows(`id:${id}:footer`)).toBe(false);
  }
});
test("Phone puts the primary approval above equal secondary actions and status", async () => {
  using app = await openPhone("./fixtures/request-geometry.tsx", { width: 390, height: 844 });
  if (!app) return;
  const once = app.layout("role:button[Allow once]")!,
    deny = app.layout("role:button[Deny]")!,
    always = app.layout("role:button[Always allow]")!,
    status = app.layout("text:Asked 4s ago")!;
  expect(once.width).toBeGreaterThan(300);
  expect(deny.width).toBeGreaterThan(120);
  expect(always.y).toBe(deny.y);
  expect(once.y).toBeLessThan(deny.y);
  expect(status.y).toBeGreaterThan(deny.y);
  for (const action of [once, deny, always]) expect(action.height).toBe(44);
  expect(app.layout("id:decided:decision")!.width).toBeLessThanOrEqual(374);
});
