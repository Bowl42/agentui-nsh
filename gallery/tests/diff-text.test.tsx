// Source Text play: hunk headers and native row colors distinguish additions from removals.
// Matches agentui `src/components/diff-block.tsx` (af666c4): separate title/stat header texts,
// empty-file messages in the body, and hunk headers only when a file has more than one hunk.
import { test, open, expect } from "nsh/test";
test("DiffBlock Text: two hunks preserve row variants and file metadata", async () => {
  using app = await open("./fixtures/diff-text.tsx", { platform: "macos", width: 1000, height: 1500 });
  for (const label of [
    "src/images.ts",
    "+3 −2",
    "old.ts → cache.ts",
    "No lines changed",
    "logo.png",
    "Binary file",
    "README.md",
    "+1 −1",
  ])
    expect(app.texts()).toContain(label);
  expect(app.texts().filter((t) => t.startsWith("@@")).length).toBe(2);
  expect(app.spanStyle("text:old key")!.color !== app.spanStyle("text:new key")!.color).toBe(true);
});
