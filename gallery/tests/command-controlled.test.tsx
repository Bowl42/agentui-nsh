// Source controlled highlight sequences must select and reveal the same native row.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/command-controlled.tsx";
test("controlled command follows caller selection and wraps highlight into view", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.keyboard.press("up");
  expect(app.texts()).toContain("Preview: result-35");

  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Chosen: result-35");
  const list = app.layout("role:listbox")!,
    row = app.layout("role:option[Result 35]")!;
  expect(row.y + row.height).toBeLessThanOrEqual(list.y + list.height + 1);
  await app.keyboard.press("down");
  expect(app.texts()).toContain("Preview: result-1");
  await app.press("role:button[Choose third]");
  await app.type("label:Search results", "");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Chosen: result-3");
});
test("controlled command ArrowDown keeps every highlighted row visible", async () => {
  const app = await open(fixture, { platform: "macos" });
  for (let i = 2; i <= 35; i++) {
    await app.keyboard.press("down");
    expect(app.texts()).toContain(`Preview: result-${i}`);
    const list = app.layout("role:listbox")!,
      row = app.layout(`role:option[Result ${i}]`)!;
    expect(row.y).toBeGreaterThanOrEqual(list.y - 1);
    expect(row.y + row.height).toBeLessThanOrEqual(list.y + list.height + 1);
  }
});
for (const mode of ["controlled", "uncontrolled"])
  test(`${mode} command restores the highlighted value across remount`, async () => {
    const app = await open(fixture, { platform: "macos" });
    await app.press("role:button[Choose third]");
    if (mode === "uncontrolled") await app.press("role:button[Uncontrolled]");
    await app.press("role:button[Remount]");
    await app.wait(50);
    await app.type("label:Search results", "");
    await app.keyboard.press("enter");
    expect(app.texts()).toContain("Chosen: result-3");
  });
test("command replacement items retain the caller highlighted row", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("role:button[Choose third]");
  await app.press("role:button[Reload]");
  await app.type("label:Search results", "");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Chosen: result-3");
});

test("native command reports its action highlight without selected accessibility state", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.keyboard.press("down");
  expect(app.texts()).toContain("Preview: result-2");
  expect(app.accessibility("role:option[Result 2]")?.selected).toBe(false);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Chosen: result-2");
});

test("paged command replaces Show more and keeps boundary keyboard navigation", async () => {
  const app = await open("fixtures/command-controlled.tsx", { platform: "macos", reducedMotion: true });
  await app.press("role:button[Paged]");
  await app.wait(50);
  await app.type("label:Search results", "");
  // agentui's (cmdk's): End in the search field goes to the last row, Home to the first (the TSX
  // library left them to the field's caret).
  await app.keyboard.press("end");
  expect(app.texts()).toContain("Preview: more");
  await app.keyboard.press("enter");
  expect(app.count("role:option[Show more]")).toBe(0);
  for (const [key, value] of [
    ["up", "result-35"],
    ["down", "result-1"],
    ["end", "result-35"],
    ["home", "result-1"],
    ["up", "result-35"],
  ]) {
    await app.keyboard.press(key);
    expect(app.texts()).toContain(`Preview: ${value}`);
  }
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Chosen: result-35");
});
