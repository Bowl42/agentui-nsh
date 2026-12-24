// Footer menus act independently of Retry and the running state hides all footer actions.
import { expect, open, test } from "nsh/test";
test("footer retry and menu actions stay distinct", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800 });
  await app.press("id:page:agent-turn-footer");
  await app.press("Retry");
  expect(app.texts()).toContain("Retries 1, alternatives 0, hidden 0");
  await app.press("More ways to retry");
  await app.press("Try another setting");
  expect(app.texts()).toContain("Retries 1, alternatives 1, hidden 0");
  await app.press("More");
  await app.press("Hide this turn");
  expect(app.texts()).toContain("Retries 1, alternatives 1, hidden 1");
});
test("footer hides while running and shows details on demand", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800 });
  await app.press("id:page:agent-turn-footer");
  expect(app.shows("role:button[Retry stopped turn]")).toBe(false);
  await app.press("id:footer:stop");
  expect(app.shows("role:button[Retry stopped turn]")).toBe(true);
  await app.press("id:footer:details");
  expect(app.texts()).toContain("12k cached");
  await app.keyboard.press("escape");
  expect(app.texts()).not.toContain("12k cached");
});

test("compact footer hides optional actions and retains its final fact", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 900 });
  await app.press("id:page:agent-turn-footer");
  expect(app.shows("role:button[Narrow optional]")).toBe(false);
  expect(app.shows("role:button[Narrow options]")).toBe(false);
  expect(app.texts()).not.toContain("Hidden model");
  expect(app.texts()).toContain("12:06");
  expect(app.layout("role:button[Narrow copy]")!.height).toBe(40);
});
