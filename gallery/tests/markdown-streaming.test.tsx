// Locks visible Markdown results after append, late footnote definitions and non-append edits.
import { expect, open, test } from "nsh/test";
test("streaming Markdown resolves late footnotes and replaces earlier blocks without stale text", async () => {
  const app = await open("./fixtures/markdown-streaming.tsx", { width: 900, height: 700 });
  const text = () => app.texts().join("\n");
  expect(text().includes("Acme first paragraph.")).toBe(true);
  await app.press("Append");
  expect(text().includes("Tail grows.")).toBe(true);
  await app.press("Footnote");
  expect(text().includes("Acme footnote.")).toBe(true);
  await app.press("Edit earlier");
  expect(text().includes("Revised first paragraph.")).toBe(true);
  expect(text().includes("Revised footnote.")).toBe(true);
  expect(text().includes("Acme first paragraph.")).toBe(false);
  expect(text().includes("Acme footnote.")).toBe(false);
  await app.press("Replace");
  expect(text().includes("Replacement only.")).toBe(true);
  expect(text().includes("Sam second paragraph.")).toBe(false);
  expect(text().includes("Revised footnote.")).toBe(false);
});
