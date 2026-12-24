// Source TouchTabletKeyboard centers the dialog in the space a 400pt keyboard leaves.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("TouchTabletKeyboard centers the field dialog above the keyboard", async () => {
  const app = await openPhone("./fixtures/field-phone.tsx", {
    width: 820,
    height: 1180,
    modules: { nsh: { keyboardFrame: { height: 400, duration: 0 }, platform: { os: "ios", idiom: "pad" } } },
  });
  if (!app) return;
  await app.press("id:rename");
  await app.waitFor("id:name");
  expect(app.shows("id:cover-page:header")).toBe(false);
  const field = app.layout("id:name")!,
    save = app.layout("role:button[Save]")!,
    title = app.layout("text:Rename conversation")!;
  // The panel has 16pt padding outside the title and footer.
  const top = title.y - 16,
    bottom = save.y + save.height + 16;
  expect(bottom <= 780).toBe(true);
  expect(Math.abs((top + bottom) / 2 - 390) <= 1).toBe(true);
  expect(field.y > top).toBe(true);
  expect(app.shows("Field not focused")).toBe(true);
});
