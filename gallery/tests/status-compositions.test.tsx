// Geometry and action coverage for the source InPopover and Statuses plays.
import { open, test, expect } from "nsh/test";
test("InPopover aligns the embedded plan with the popup content edges", async () => {
  using app = await open("fixtures/status-compositions.tsx", { platform: "macos", width: 900, height: 900 });
  await app.press("Plan");
  const plan = app.layout("id:plan")!,
    body = app.layout("id:plan-popup:body")!;
  expect(plan.x).toBe(body.x);
  expect(plan.y).toBe(body.y);
  expect(plan.width).toBe(body.width);
  expect(plan.width).toBe(320);
  expect(app.accessibility("id:plan >> role:progressbar[1 of 2]")?.value).toBe("50%");
});
test("Statuses names all six errors with four distinct static marks and an inert retry spinner", async () => {
  using app = await open("fixtures/status-compositions.tsx", {
    platform: "macos",
    width: 900,
    height: 900,
    clock: { time: 1000 },
  });
  expect(app.count("role:alert")).toBe(6);
  expect(app.texts()).toContain("Retrying… · attempt 3 of 5");
  expect(app.texts()).toContain("Gave up after 5 attempts");
  expect(app.texts()).toContain("Try again later, or pick another model.");
  expect(app.texts()).toContain("Cancelled");
  expect(app.texts()).toContain("No answer came: it may have gone through. Check before trying again.");
  expect(app.count("id:error:retrying:spinner")).toBe(1);
  for (const [status, icon] of [
    ["waiting", "Clock01"],
    ["exhausted", "Alert02"],
    ["failed", "Alert02"],
    ["cancelled", "CancelCircle"],
    ["unknown", "HelpCircle"],
  ])
    expect(app.count(`id:error:${status}:mark:${icon}`)).toBe(1);
  expect(app.texts()).toContain("Retries 0");
  await app.press("Send again");
  expect(app.texts()).toContain("Retries 1");
});
