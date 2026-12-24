// agentui's truncating link (a table's title): a long label ends in an ellipsis inside the button, not clipped at both ends.
import { test, open, expect } from "nsh/test";
test("a long Button label shrinks to one line inside its width", async () => {
  using app = await open("./fixtures/button-long-label.tsx", { platform: "macos", width: 500, height: 200 });
  const button = app.layout("id:link")!;
  const text = app.layout("text:A very long shared conversation title that will not fit in this column at all")!;
  expect(button.width).toBe(224);
  expect(text.x).toBeGreaterThanOrEqual(button.x);
  expect(text.x + text.width).toBeLessThanOrEqual(button.x + button.width);
  expect(text.height).toBe(app.layout("text:Open")!.height);
  expect(text.clipped).toBe(false);
});
