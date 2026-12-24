// Pins LongText Words: spaced Markdown prose remains intact without reveal buttons.
import { expect, open, test } from "nsh/test";
test("Words keeps ordinary prose without long-run disclosure", async () => {
  using app = await open("./fixtures/long-words.tsx", { width: 800, height: 800 });
  expect(app.count("role:button")).toBe(0);
  expect(app.texts().join("\n")).toContain("A sentence of ordinary words that goes on. ".repeat(199));
});
