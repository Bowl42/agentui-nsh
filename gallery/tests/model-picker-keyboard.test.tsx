// Source TouchKeyboard keeps the full page and its search above a simulated keyboard.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("TouchKeyboard fixes search below the header while its model cards scroll", async () => {
  const app = await openPhone("./fixtures/model-picker-keyboard.tsx", {
    width: 390,
    height: 844,
    modules: { nsh: { keyboardFrame: { height: 300, duration: 0 } } },
  });
  if (!app) return;
  await app.press("id:picker");
  await app.waitFor("label:Search models");
  const page = app.layout("id:model-picker:popup:content")!,
    search = app.layout("label:Search models")!;
  expect(page.y).toBe(0);
  expect(page.y + page.height).toBe(544);
  await app.scroll("id:model-picker:popup:body", 1000);
  expect(app.layout("label:Search models")!.y).toBe(search.y);
  expect(search.y >= app.layout("id:model-picker:nav")!.height).toBe(true);
});
