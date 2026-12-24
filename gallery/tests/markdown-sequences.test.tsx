// Locks accessible heading offsets and streamed output equivalence to a fresh parse.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/markdown-sequences.tsx", { platform: "macos", width: 1000, height: 1200 });
test("HeadingOffset changes semantic levels without changing the visual heading size", async () => {
  using app = await start();
  for (const [label, level] of [
    ["Title", 3],
    ["Section", 4],
    ["Part", 5],
    ["Deep", 6],
    ["Deeper", 6],
  ] as const)
    expect(app.accessibility("role:header[" + label + "]")?.level).toBe(level);
  expect(app.spanStyle("text:Title").fontSize).toBe(22);
  expect(app.spanStyle("text:Section").fontSize).toBe(18);
});
test("StreamedBlocks kept output equals fresh output through footnotes and replacement", async () => {
  using app = await start();
  const compare = () => {
    const texts = app.texts();
    const kept = texts.slice(texts.indexOf("Kept start") + 1, texts.indexOf("Kept end"));
    const fresh = texts.slice(texts.indexOf("Fresh start") + 1, texts.indexOf("Fresh end"));
    expect(kept).toEqual(fresh);
  };
  for (let i = 0; i < 16; i++) {
    await app.press("Chunk");
    compare();
  }
  await app.press("Replace");
  compare();
  expect(app.texts().filter((t) => t === "Replaced acme answer.").length).toBe(2);
});
