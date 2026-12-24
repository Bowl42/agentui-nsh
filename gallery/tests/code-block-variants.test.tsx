// Ported code-block source plays exercise actual native copy feedback, actions and fold state.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/code-block-variants.tsx";
test("code header copy is 28 points and copies the complete source by keyboard", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.layout("role:button[Copy]")!.height).toBe(28);
  expect(app.layout("role:button[Copy]")!.width).toBe(28);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.clipboard()).toBe("build acme\nFinished.");
  expect(app.count("role:button[Copied]")).toBe(1);
});
test("code copy labels use the caller words for successful feedback", async () => {
  const app = await open(fixture);
  await app.press("role:button[Copy words]");
  await app.press("role:button[Copy output]");
  expect(app.count("role:button[Output copied]")).toBe(1);
});
test("code copy feedback resets when the source changes", async () => {
  const app = await open(fixture);
  await app.press("role:button[Changed]");
  await app.press("role:button[Copy]");
  expect(app.count("role:button[Copied]")).toBe(1);
  await app.press("role:button[More output]");
  expect(app.count("role:button[Copy]")).toBe(1);
  await app.press("role:button[Copy]");
  expect(app.clipboard()).toBe("build acme\nFinished.\nMore output.");
});
for (const mode of ["Refused", "Unavailable"])
  test(`code copy ${mode.toLowerCase()} shows retryable failure`, async () => {
    const app = await open(fixture);
    await app.press(`role:button[${mode}]`);
    await app.press("role:button[Copy]");
    expect(app.count("role:button[Could not copy]")).toBe(1);
    expect(app.count("role:button[Copied]")).toBe(0);
    await app.press("role:button[Could not copy]");
    expect(app.count("role:button[Could not copy]")).toBe(1);
  });
test("late code copy completion cannot mark replacement source copied", async () => {
  const app = await open(fixture);
  await app.press("role:button[Late]");
  await app.press("role:button[Copy]");
  await app.press("role:button[More output]");
  await app.press("role:button[Finish copy]");
  expect(app.count("role:button[Copied]")).toBe(0);
  expect(app.count("role:button[Copy]")).toBe(1);
});
for (const colorScheme of ["light", "dark"] as const)
  test(`compact code normal and error surfaces match in ${colorScheme}`, async () => {
    const app = await open(fixture, { colorScheme });
    await app.press("role:button[Small]");
    expect(app.viewStyle("id:error")?.backgroundColor).toBe(app.viewStyle("id:normal")?.backgroundColor);
    expect(app.layout("id:normal:header")!.height).toBe(32);
    expect(app.layout("id:error:header")!.height).toBe(32);
  });
test("destructive code stays grayscale with medium title weight", async () => {
  const app = await open(fixture);
  await app.press("role:button[Destructive]");
  expect(app.spanStyle("text:Failure").fontWeight).toBe(500);
  const color = app.spanStyle("text:Failure").color!;
  const rgb = [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16));
  expect(Math.max(...rgb) - Math.min(...rgb)).toBeLessThan(3);
});
test("empty code retains its header and copies an empty source safely", async () => {
  const app = await open(fixture);
  await app.press("role:button[Empty]");
  expect(app.layout("id:empty")!.height).toBeGreaterThan(36);
  expect(app.count("role:button[Show all]")).toBe(0);
  await app.press("role:button[Copy]");
  expect(app.clipboard()).toBe("");
});
test("code header action toggles wrapping before the copy action", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("role:button[Actions]");
  const before = app.layout("id:actions:code")!.height;
  for (let i = 0; i < 20 && app.viewStyle("role:button[Wrap lines]")?.opacity !== 0.75; i++)
    await app.keyboard.press("tab");
  expect(app.viewStyle("role:button[Wrap lines]")?.opacity).toBe(0.75);
  await app.keyboard.press("space");
  expect(app.accessibility("role:button[Wrap lines]")?.pressed).toBe("true");
  expect(app.layout("id:actions:code")!.height).toBeGreaterThan(before);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.count("role:button[Copied]")).toBe(1);
});
test("fold labels include line counts and a separately named collapse action", async () => {
  const app = await open(fixture);
  await app.press("role:button[Fold words]");
  await app.press("role:button[Expand output 30 rows]");
  expect(app.accessibility("role:button[Fold output 30 rows]")?.expanded).toBe(true);
  await app.press("role:button[Collapse output]");
  expect(app.accessibility("role:button[Expand output 30 rows]")?.expanded).toBe(false);
});
test("code at the fold limit shows every line without fold controls", async () => {
  const app = await open(fixture);
  await app.press("role:button[Short]");
  expect(app.count("role:button[Show all 12 lines]")).toBe(0);
  expect(app.count("role:button[Collapse]")).toBe(0);
  await app.press("role:button[Copy]");
  expect(app.clipboard()!.split("\n").length).toBe(12);
});
test("streaming folded code updates the count while retaining visible height", async () => {
  const app = await open(fixture);
  await app.press("role:button[Streaming]");
  const before = app.layout("id:stream")!.height;
  expect(app.count("role:button[Show all 500 lines]")).toBe(1);
  await app.press("role:button[Add a line]");
  expect(app.count("role:button[Show all 501 lines]")).toBe(1);
  expect(app.layout("id:stream")!.height).toBe(before);
  await app.press("role:button[Copy]");
  expect(app.clipboard()!.split("\n").length).toBe(501);
});
