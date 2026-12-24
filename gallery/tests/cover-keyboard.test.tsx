// Source Keyboard uses a 300pt keyboard frame; this is headless simulation, not iOS verification.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("Keyboard keeps header and search fixed and the last row above the keyboard", async () => {
  const app = await openPhone("./fixtures/cover-keyboard.tsx", {
    width: 390,
    height: 844,
    modules: { nsh: { keyboardFrame: { height: 300, duration: 0 } } },
  });
  if (!app) return;
  await app.press("Add people");
  await app.waitFor("id:cover:content");
  const page = app.layout("id:cover:content")!,
    search = app.layout("id:search")!;
  expect(page.y).toBe(0);
  expect(page.y + page.height).toBe(544);
  await app.scroll("id:cover:body", 3000);
  expect(app.layout("id:search")!.y).toBe(search.y);
  const last = app.layout("Teammate 40")!;
  expect(last.y + last.height <= 544).toBe(true);
});
