// Native row geometry gives wrapped gutters a shared baseline and clips folding at a visual-line boundary.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/code-lines.tsx", { platform: "macos", width: 900, height: 900 });
test("FoldWrapped clips at twelve visual lines while source gutters follow wrapped rows", async () => {
  using app = await start();
  const content = app.layout("id:wrapped:content")!,
    first = app.layout("id:wrapped:line-0")!,
    second = app.layout("id:wrapped:line-1")!;
  expect(first.height).toBeGreaterThan(20);
  expect(second.y).toBe(first.y + first.height);
  expect(content.height).toBe(248);
  expect(first.y - content.y + 12 * 20).toBe(content.height);
  await app.press("id:wrapped >> role:button[Show all 40 lines]");
  expect(app.layout("id:wrapped:content")!.height).toBeGreaterThan(content.height);
});
test("FoldFocus expands when keyboard focus reaches an interactive hidden line", async () => {
  using app = await start();
  const before = app.layout("id:linked:content")!.height;
  for (let i = 0; i < 8 && app.layout("id:linked:content")!.height === before; i++) await app.keyboard.press("tab");
  expect(app.layout("id:linked:content")!.height).toBeGreaterThan(before);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Link activated");
});
test("FoldSteady settles when the surrounding column widens and resets for shorter code", async () => {
  using app = await open("./fixtures/code-steady.tsx", { platform: "macos", width: 900, height: 700 });
  await app.wait(350);
  expect(app.layout("id:column")!.width).toBe(340);
  expect(app.texts()).toContain("Fold changes 1");
  await app.press("Replace with short code");
  expect(app.layout("id:column")!.width).toBe(300);
  expect(app.count("role:button[Show all 1 lines]")).toBe(0);
});
