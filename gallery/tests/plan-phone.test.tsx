// Source Phone orders full-width decision actions on touch; desktop hosts cannot simulate the idiom.
import { expect, test } from "nsh/test";
import { openPhone } from "./phone";
test("Phone places Implement above Revise with full-width 44 point actions", async () => {
  using app = await openPhone("./fixtures/plan-keyboard.tsx", { width: 390, height: 700 });
  if (!app) return;
  const accept = app.layout("role:button[Implement]")!,
    revise = app.layout("role:button[Revise]")!;
  expect(accept.width).toBeGreaterThan(300);
  expect(accept.height).toBe(44);
  expect(revise.height).toBe(44);
  expect(accept.y + accept.height).toBeLessThanOrEqual(revise.y);
  await app.press("Implement");
  expect(app.texts()).toContain("Accepts 1");
});
