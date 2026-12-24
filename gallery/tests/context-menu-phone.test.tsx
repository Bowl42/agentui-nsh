// Source context menu Phone: long press opens native choices; touch selects and dismisses.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("phone context menu opens by long press with touch rows and dismisses after selection", async () => {
  const app = await openPhone("./fixtures/context-menu.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.longPress("id:trigger");
  await app.wait(400);
  expect(app.count("role:menuitem[Copy]")).toBe(1);
  expect(app.count("text:report.pdf")).toBe(1);
  const menu = app.layout("role:menu")!;
  expect(menu.x).toBe(0);
  expect(menu.width).toBe(390);
  expect(menu.y + menu.height).toBe(844);
  expect(app.layout("role:menuitem[Copy]")!.height).toBe(44);
  await app.press("role:menuitem[Copy]");
  await app.wait(400);
  expect(app.texts()).toContain("Selected: copy");
  expect(app.count("role:menuitem[Copy]")).toBe(0);
});
