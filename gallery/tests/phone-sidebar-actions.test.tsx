// PhoneSidebar source play checks modal naming, folded status clearance and expanded touch hit regions.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("PhoneSidebar names navigation and keeps folded marks clear of always-visible touch actions", async () => {
  const app = await open("fixtures/phone-sidebar-actions.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count("role:dialog[Projects and conversations]")).toBe(1);
  expect(app.count("role:button[Close]")).toBe(0);
  expect(app.count("role:button[More for Review app]")).toBe(1);
  for (const [name, status] of [
    ["app", "Running"],
    ["tools", "Needs you"],
  ]) {
    await app.press(`role:button[${name}]`);
    expect(app.accessibility(`role:button[${name} ${status}]`)?.expanded).toBe(false);
    const mark = app.layout(`role:button[${name} ${status}] >> label:${status}`)!;
    const action = app.layout(`role:button[New conversation in ${name}]`)!;
    expect(mark.x + mark.width).toBeLessThanOrEqual(action.x);
  }
  const create = "role:button[New conversation in app]";
  const box = app.layout(create)!;
  await app.press(create, { position: { x: box.width / 2, y: -7 } });
  expect(app.count("role:dialog")).toBe(0);
  expect(app.texts()).toContain("New:app");
});
