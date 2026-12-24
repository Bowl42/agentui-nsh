// Phone fold actions have real forty-four point frames, not only desktop-sized visual targets.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("phone code fold bar and header collapse provide forty-four point targets", async () => {
  const app = await openPhone("fixtures/code-scrolled.tsx", {});
  if (!app) return;
  expect(app.layout("role:button[Show less 30 lines]")!.height).toBe(44);
  const collapse = app.layout("role:button[Collapse]")!;
  expect([collapse.width, collapse.height]).toEqual([44, 44]);
  await app.press("role:button[Collapse]");
  expect(app.accessibility("role:button[Show all 30 lines]")!.expanded).toBe(false);
  await app.press("role:button[Show all 30 lines]");
  expect(app.accessibility("role:button[Show less 30 lines]")!.expanded).toBe(true);
});
