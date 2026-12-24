// Plan totals update from item status, including empty lists and custom label functions.
import { expect, open, test } from "nsh/test";
test("todo list updates totals and custom labels", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:todo-list");
  expect(app.texts()).toContain("1 of 3");
  expect(app.texts()).toContain("0 of 0");
  expect(app.texts()).toContain("1/3 complete");
  await app.press("id:todo:complete");
  expect(app.texts()).toContain("3 of 3");
  expect(app.texts()).toContain("3/3 complete");
});
