// Keeps the whole-source copy demo separate from the code block's own copy action.
import { open, test, expect } from "nsh/test";
test("Markdown gallery labels its whole-source copy demonstration", async () => {
  using app = await open("./fixtures/markdown-page.tsx", { width: 900, height: 1200 });
  const heading = app.layout("text:Copy Markdown source")!;
  const copy = app.layout("id:copy-markdown-source")!;
  const next = app.layout("text:Unclosed fence while streaming")!;
  expect(copy.y).toBeGreaterThan(heading.y + heading.height);
  expect(copy.y + copy.height).toBeLessThan(next.y);
  expect(app.spanStyle("text:Copy Markdown source").fontSize).toBe(13);
});
