// agentui's project section: a 32pt heading row (title centered) and its description 2pt apart, then 12pt to the content.
import { test, open, expect } from "nsh/test";
test("a project section groups its heading and description, 12pt above its content", async () => {
  using app = await open("./fixtures/project-section-head.tsx", { platform: "macos", width: 600, height: 400 });
  const top = 24; // the window's p-6
  const title = app.layout("text:Models")!;
  expect(title.y + title.height / 2).toBe(top + 16);
  const description = app.layout("text:1/32")!;
  expect(description.y).toBe(top + 32 + 2);
  expect(app.layout("id:body-a")!.y - (description.y + description.height)).toBe(12);
  const notes = app.layout("text:Notes")!;
  const notesTop = notes.y + notes.height / 2 - 16;
  expect(app.layout("id:body-b")!.y).toBe(notesTop + 32 + 12);
});
