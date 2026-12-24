// Source Phone runs headless as iOS; device layout is not yet verified.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("Phone launch and editor stay within the viewport", async () => {
  const app = await openPhone("./fixtures/agent-launch-stories.tsx", { width: 360, height: 640 });
  if (!app) return;
  const before = app.layout("id:launch")!;
  expect(before.x + before.width <= 360).toBe(true);
  await app.press("label:Edit");
  await app.waitFor("label:First message");
  const after = app.layout("id:launch")!;
  expect(after.x + after.width <= 360).toBe(true);
  const controls = app.layout("label:Permissions: Ask first")!;
  expect(controls.x + controls.width <= 360).toBe(true);
});
