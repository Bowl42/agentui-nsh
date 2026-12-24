// Source held presentation: fixed full-window arc, named slide targets and recording time.
import { open, test, expect } from "nsh/test";
test("held overlay keeps its targets above the arc and shows time", async () => {
  const app = await open("./fixtures/composer-talk-overlay.tsx", { platform: "macos", width: 390, height: 844 });
  const arc = app.layout("id:hold:arc")!,
    cancel = app.layout("id:hold:cancel")!,
    edit = app.layout("id:hold:edit")!;
  expect(arc.y + arc.height).toBe(844);
  expect(740 - arc.y).toBe(48);
  expect(arc.y - cancel.y - cancel.height).toBe(24);
  expect(edit.y).toBe(cancel.y);
  expect(cancel.height).toBe(48);
  expect(edit.x > cancel.x + cancel.width).toBe(true);
  expect(app.shows("0:06")).toBe(true);
});
