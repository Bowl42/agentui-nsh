// Checks mixed table/code geometry from the source TableAndCode play.
import { expect, open, test } from "nsh/test";
test("TableAndCode aligns numeric columns and keeps the seven-line code header and gutter", async () => {
  using app = await open("./fixtures/markdown-table-code.tsx", { platform: "macos", width: 900, height: 700 });
  const right = (text: string) => {
    const box = app.layout("text:" + text)!;
    return box.x + box.width;
  };
  expect(right("Before")).toBe(right("38 KB"));
  expect(right("After")).toBe(right("6 KB"));
  const first = app.layout("text:111 KB >> nth=0")!,
    second = app.layout("text:888 KB >> nth=1")!;
  expect(first.width).toBe(second.width);
  const code = app.texts().find((text) => text.startsWith("export default"))!;
  expect(code.split("\n").length).toBe(7);
  const block = app.layout("id:answer:code:block")!;
  expect(app.layout("id:answer:code:block:header")!.height).toBe(36);
  expect(app.layout("text:" + code)!.x - block.x).toBe(41);
});
