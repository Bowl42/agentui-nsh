// Ports RowDetails and touch two-line heights; phone geometry is not iOS device verification.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
// On the Rust sidebar: rows named by title and status (no " · "), parts found by
// their text; a row's detail is text (agentui's may be a node: not taken), one line of agentui's
// `h-4` (16pt).
const center = (r: { y: number; height: number }) => r.y + r.height / 2;
test("RowDetails keeps icons status and time on the first line and clamps rich detail", async () => {
  const app = await open("fixtures/sidebar-detail-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  const title = app.layout("text:Review details")!;
  expect(app.layout("role:link[Review details Running]")!.height).toBeGreaterThan(
    app.layout("role:link[Older conversation]")!.height,
  );
  for (const id of ["id:sidebar-icon:run", "role:navigation >> text:now", "label:Running"]) {
    expect(Math.abs(center(app.layout(id)!) - center(title))).toBeLessThanOrEqual(1);
  }
  expect(title.x).toBe(app.layout("role:button[app] >> text:app")!.x);
  expect(app.layout("text:Older conversation")!.x).toBe(title.x);
  expect(app.layout("text:A long example worktree name that must stay on one line")!.height).toBe(16);
  expect(app.layout("text:A long example worktree name that must stay on one line")!.width).toBeLessThan(200);
});
phoneTest("TwoLinesUnderAFinger grows detail rows beyond the touch minimum", async () => {
  const app = await open("fixtures/sidebar-detail-stories.tsx", { platform: "ios", width: 1000, height: 800 });
  await app.press("role:button[Toggle Sidebar]");
  const single = app.layout("role:link[Older conversation]")!,
    two = app.layout("role:link[Review details Running]")!;
  expect(single.height).toBeGreaterThanOrEqual(44);
  expect(two.height).toBeGreaterThan(single.height);
  const detail = app.layout("text:linux-box · example")!;
  expect(detail.y + detail.height).toBeLessThanOrEqual(two.y + two.height);
});
