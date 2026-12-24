// Source Open and ByTheTrigger: row semantics, aligned labels and native anchor clearance.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-select-layout.tsx", { platform: "macos", width: 640, height: 640 });
test("Open shows descriptions, one checked choice and aligned labels", async () => {
  const app = await start();
  await app.press("id:layout-choice");
  await app.waitFor("role:option");
  expect(app.texts()).toContain("Answers questions.");
  expect(app.texts()).toContain("Plans the work.");
  // agentui's options are named by their words and chosen by aria-selected
  //.
  const ask = app.accessibility("role:option[Ask Answers questions.]");
  const plan = app.accessibility("role:option[Plan Plans the work.]");
  expect(ask?.selected).toBe(true);
  expect(plan?.selected).toBe(false);
  expect(app.layout("text:Answers questions.")!.x).toBe(app.layout("text:Plans the work.")!.x);
  const tick = app.layout("id:layout-choice:tick:ask")!;
  expect(tick.x).toBe(app.layout("id:layout-choice:tick:plan")!.x);
  // agentui's tick is `size-3.5`.
  expect(tick.width).toBe(14);
  const row = app.layout("role:option[Ask Answers questions.]")!;
  expect(Math.abs(row.x + row.width - tick.x - tick.width - 8)).toBeLessThanOrEqual(1);
  await app.keyboard.press("arrowdown");
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: plan");
  await app.waitUntil(() => app.count("role:option") === 0);
});
test("ByTheTrigger leaves four points above the trigger", async () => {
  const app = await start();
  await app.setViewport(640, 640);
  await app.press("id:layout-choice");
  await app.waitFor("id:layout-choice:content");
  const trigger = app.layout("id:layout-choice")!;
  const popup = app.layout("id:layout-choice:content")!;
  // agentui's popup is the list's own surface (`p-0`): 4 points from its foot to the trigger.
  expect(Math.round(trigger.y - popup.y - popup.height)).toBe(4);
});

test("Default returns keyboard activation to the trigger after choosing", async () => {
  const app = await start();
  await app.press("id:layout-choice");
  await app.waitFor("role:option");
  await app.keyboard.press("arrowdown");
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: plan");
  await app.waitUntil(() => app.count("role:option") === 0);
  await app.keyboard.press("space");
  await app.waitFor("role:option");
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.count("role:option") === 0);
  expect(app.texts()).toContain("Chosen: plan");
});

test("ModeFooter follows the choices and keyboard activation retains the popup", async () => {
  const app = await start();
  await app.press("id:footer-choice");
  await app.waitFor("id:footer");
  const row = app.layout("role:option[Plan]")!;
  expect(app.layout("id:footer")!.y >= row.y + row.height).toBe(true);
  expect(app.texts()).toContain("Applies to this conversation only");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.waitFor("Learned: 1");
  expect(app.shows("role:option[Plan]")).toBe(true);
});
// Home/End use Command.highlight after a frame, leaving native scrolling in charge.
test("LongList keeps search above scrolling choices and contains the last row", async () => {
  const app = await start();
  await app.press("id:long-choice");
  await app.waitFor("label:Search");
  await app.keyboard.press("arrowdown");
  await app.keyboard.press("end");
  await app.waitFor("role:option[Mode 30]");
  const last = app.layout("role:option[Mode 30]")!;
  const popup = app.layout("id:long-choice:content")!;
  expect(last.y + last.height <= popup.y + popup.height + 1).toBe(true);
  expect(popup.y >= 0 && popup.y + popup.height <= 640).toBe(true);
  expect(app.layout("label:Search")!.y >= popup.y).toBe(true);
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: mode-30");
});
test("LongList End follows filtered results and Home returns to their first choice", async () => {
  const app = await start();
  await app.press("id:long-choice");
  await app.waitFor("label:Search");
  // agentui's End and Home move among the items (from the search, Down goes to them),
  // and the list's own search starts empty as it opens again.
  await app.type("label:Search", "Mode 2");
  await app.keyboard.press("arrowdown");
  await app.keyboard.press("end");
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: mode-29");
  await app.waitUntil(() => app.count("role:option") === 0);
  await app.press("id:long-choice");
  await app.waitFor("label:Search");
  await app.type("label:Search", "Mode 2");
  await app.keyboard.press("arrowdown");
  await app.keyboard.press("end");
  await app.keyboard.press("home");
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: mode-2");
});
