// Ports Clamp count, six-line geometry, controlled disclosure and hidden whole-word-count behavior.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/clamp-stories.tsx", { platform: "macos", width: 700, height: 1500 });
test("Default counts all lines and words and returns to six lines", async () => {
  using app = await start();
  expect(app.count("id:short >> role:button")).toBe(0);
  expect(app.layout("id:default:content")!.height).toBe(120);
  expect(app.texts()).toContain("12 lines");
  expect(app.texts()).toContain("36 words");
  await app.press("id:default >> role:button[Show all]");
  expect(app.accessibility("id:default >> role:button[Show less]")?.expanded).toBe(true);
  expect(app.layout("id:default:content")!.height).toBe(240);
  await app.press("id:default >> role:button[Show less]");
  expect(app.layout("id:default:content")!.height).toBe(120);
});
test("Labels retains functional counts and custom expand collapse words", async () => {
  using app = await start();
  expect(app.texts()).toContain("12 rows total");
  expect(app.texts()).toContain("36 terms");
  await app.press("Read all lines");
  expect(app.shows("Fold lines")).toBe(true);
  await app.press("Fold lines");
  expect(app.shows("Read all lines")).toBe(true);
});
test("Controlled fold reports the requested state to its owner once", async () => {
  using app = await start();
  await app.press("id:controlled >> role:button[Show less]");
  expect(app.texts()).toContain("Closed; changes 1");
  expect(app.accessibility("id:controlled >> role:button[Show all]")?.expanded).toBe(false);
  await app.press("id:controlled >> role:button[Show all]");
  expect(app.texts()).toContain("Open; changes 2");
});
test("LengthNarrow moves the complete word count below the clipped first line", async () => {
  using app = await start();
  const counts = app.layout("id:narrow:counts")!,
    lines = app.layout("id:narrow:lines")!;
  expect(lines.y + lines.height).toBeLessThan(counts.y + counts.height + 1);
  expect(app.shows("id:narrow:words")).toBe(false);
  expect(app.count("id:narrow >> role:button[Show all]")).toBe(1);
  await app.press("Resize counts");
  expect(app.shows("id:narrow:words")).toBe(true);
  expect(app.texts()).toContain("36 words");
  expect(app.layout("id:narrow:words")!.y).toBe(app.layout("id:narrow:lines")!.y);
  await app.press("Resize counts");
  expect(app.shows("id:narrow:words")).toBe(false);
});
