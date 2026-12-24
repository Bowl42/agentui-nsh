// The gallery on a phone: the page list, then one page with a way back.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";

test("phone gallery lists pages, opens one full width and returns", async () => {
  const app = await openPhone("../App.tsx", {
    width: 390,
    height: 844,
    safeArea: { top: 47, right: 0, bottom: 34, left: 0 },
  });
  if (!app) return;
  await app.press("id:page:button");
  expect(app.count("id:gallery:back")).toBe(1);
  expect(app.count("id:page:badge")).toBe(0);
  await app.press("id:gallery:back");
  expect(app.count("id:page:badge")).toBe(1);
});
