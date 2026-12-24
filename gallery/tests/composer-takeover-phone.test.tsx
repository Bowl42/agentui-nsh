// The caller's approval footer keeps its default action above finger-sized alternatives.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("Phone keeps the approval at the foot with a full-width primary action", async () => {
  const app = await openPhone("./fixtures/composer-takeover-phone.tsx", { width: 390, height: 844 });
  if (!app) return;
  const once = app.layout("role:button[Allow once]")!,
    deny = app.layout("role:button[Deny]")!,
    takeover = app.layout("id:takeover")!;
  expect(once.width > 300).toBe(true);
  expect(once.y + once.height <= deny.y).toBe(true);
  expect(deny.height).toBe(44);
  expect(844 - takeover.y - takeover.height <= 16).toBe(true);
});
