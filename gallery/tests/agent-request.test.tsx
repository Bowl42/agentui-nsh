// Exercises the source review plays: names, tri-state selection, keys and decisions.
import { expect, open, test } from "nsh/test";

test("review select all excludes disabled items and keeps their selected state", async () => {
  const app = await open("fixtures/agent-request.tsx", { platform: "macos" });
  expect(app.accessibility("id:review-list:call-1")?.name).toBe("Read step 1");
  expect(app.accessibility("id:review-list:call-1")?.description).toBe(
    "Source: linux-box, Location: ~/code/app/src/step-1.ts, read",
  );
  expect(app.accessibility("id:review-list:all")?.checked).toBe("mixed");
  await app.press("Reset review");
  expect(app.accessibility("id:review-list:all")?.checked).toBe("false");
  await app.press("id:review-list:all");
  expect(app.accessibility("id:review-list:all")?.checked).toBe("true");
  expect(app.texts()).toContain("12 of 12 selected");
  expect(app.texts()).toContain(Array.from({ length: 12 }, (_, i) => `call-${i + 1}`).join(","));
  await app.press("id:review-list:all");
  expect(app.texts()).toContain("1 of 12 selected");
  expect(app.texts()).toContain("call-3");
  expect(app.accessibility("id:review-list:call-3")?.checked).toBe("true");
});

test("review is one Tab stop with list keys and scoped select all", async () => {
  const app = await open("fixtures/agent-request.tsx", { platform: "macos" });
  await app.press("Reset review");
  await app.press("id:review-list:all");
  await app.press("id:review-list:all");
  await app.press("id:review-list:call-1");
  await app.press("id:review-list:call-1");
  await app.keyboard.press("down");
  await app.keyboard.press("space");
  expect(app.accessibility("id:review-list:call-2")?.checked).toBe("true");
  await app.keyboard.press("down");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("2 of 12 selected");
  await app.keyboard.press("end");
  await app.keyboard.press("space");
  expect(app.accessibility("id:review-list:call-12")?.checked).toBe("true");
  await app.keyboard.press("home");
  await app.keyboard.press("mod+a");
  expect(app.texts()).toContain("12 of 12 selected");
  await app.keyboard.press("ctrl+a");
  expect(app.texts()).toContain("1 of 12 selected");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Denied");
  await app.keyboard.press("ctrl+a");
  expect(app.texts()).toContain("1 of 12 selected");
});

test("decided review cannot mutate and hides actions", async () => {
  const app = await open("fixtures/agent-request.tsx", { platform: "macos" });
  await app.press("Allow 2 for this session");
  await app.press("id:request-review:decision");
  expect(app.shows("id:review-list:all")).toBe(false);
  expect(app.shows("Deny")).toBe(false);
  await app.press("id:review-list:call-2");
  await app.keyboard.press("space");
  await app.keyboard.press("mod+a");
  expect(app.texts()).toContain("2 of 12 selected");
  expect(app.accessibility("id:review-list:call-2")?.checked).toBe("false");
});

test("request collapse preserves a choice and custom labels", async () => {
  const app = await open("fixtures/agent-request.tsx", { platform: "macos" });
  await app.press("Switch examples");
  await app.press("id:request-choice");
  await app.press("id:request-approval:collapse");
  expect(app.accessibility("id:request-approval:collapse")?.name).toBe("Expand");
  await app.press("Allow the example command?");
  expect(app.accessibility("id:request-choice")?.checked).toBe("true");
  await app.scroll("id:fixture-scroll", 700);
  await app.press("Fold request");
  expect(app.shows("Open request")).toBe(true);
  await app.scroll("id:fixture-scroll", -700);
  await app.press("Allow once");
  await app.press("id:request-approval:decision");
  expect(app.shows("Allow once")).toBe(false);
});

// Headless and native runs both enforce the source compact-row geometry.
test("compact cards stay 44pt and review leaves its footer visible", async () => {
  const app = await open("fixtures/agent-request.tsx", { platform: "macos", width: 640, height: 800 });
  expect(app.layout("id:review-list:scroll")!.height).toBeLessThanOrEqual(320);
  const footer = app.layout("role:button[Allow 2 for this session]")!;
  expect(footer.y + footer.height).toBeLessThanOrEqual(800);
  await app.press("Switch examples");
  expect(app.layout("id:request-compact")!.height).toBe(44);
  expect(app.layout("id:request-narrow")!.height).toBe(44);
  expect(app.layout("role:button[Take over]")!.height).toBe(28);
});
