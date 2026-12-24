// The crate's DiffBlock takes a diff's text or parsed files from TSX, and a file's actions.
import { expect, open, test } from "nsh/test";
test("DiffBlock from Rust reads text and parsed files with their actions", async () => {
  using app = await open("./fixtures/diff-rust.tsx", { platform: "macos" });
  expect(app.texts()).toContain("src/app.ts");
  expect(app.texts()).toContain("+2 −1");
  expect(app.texts()).toContain('export const enabled = true;');
  await app.press("Parsed");
  await app.waitFor("text:Open src/app.ts");
  expect(app.texts()).toContain("+2 −1");
  expect(app.spanStyle('text:export const label = "draft";')!.lineThrough).toBe(true);
});
