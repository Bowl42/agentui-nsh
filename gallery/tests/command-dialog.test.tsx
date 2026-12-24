// Source palette size and column contracts, including the phone inset.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
const fixture = "fixtures/command-dialog.tsx";
test("wide command palette stays centered and fills its fixed height after filtering", async () => {
  const app = await open(fixture, { platform: "macos", width: 1024, height: 768 });
  const panel = app.layout("id:palette")!;
  expect([panel.width, panel.height, panel.y]).toEqual([672, 512, 128]);
  expect(app.layout("id:commands:search-icon")!.x).toBe(app.layout("id:icon-calendar")!.x);
  expect(app.layout("id:heading-Suggestions")!.x + 8).toBe(app.layout("id:icon-calendar")!.x);
  expect(app.layout("label:Search commands")!.x).toBe(app.layout("id:text-calendar")!.x);
  await app.type("label:Search commands", "calc");
  expect(app.count("role:option")).toBe(1);
  expect(app.layout("id:palette")!.height).toBe(512);
  const list = app.layout("role:listbox")!;
  expect(list.y + list.height > panel.y + panel.height - 16).toBe(true);
});
test("phone command palette stays inset with aligned icon and text columns", async () => {
  const app = await openPhone(fixture, { width: 390, height: 844 });
  if (!app) return;
  expect(app.layout("id:palette")!.width).toBe(358);
  expect(app.layout("id:palette")!.x).toBe(16);
  expect(app.layout("id:commands:search-icon")!.x).toBe(app.layout("id:icon-calendar")!.x);
});

test("fixed command palette retains its viewport through filtering and closes on Escape", async () => {
  const app = await open("fixtures/command-dialog-fixed.tsx", { platform: "macos", width: 1024, height: 768 });
  // agentui's: a fixed palette keeps its Dialog's width, 24rem (`sm:max-w-sm`); the TSX library's
  // was 32rem.
  expect(app.layout("id:palette")!.width).toBe(384);
  expect(app.layout("id:palette")!.height).toBe(512);
  expect(app.layout("id:palette")!.y).toBe(128);
  await app.type("label:Search commands", "calc");
  expect(app.count("role:option")).toBe(1);
  expect(app.layout("id:palette")!.height).toBe(512);
  const list = app.layout("role:listbox")!;
  expect(list.y + list.height > 624).toBe(true);
  await app.keyboard.press("escape");
  await app.wait(100);
  await app.keyboard.press("escape");
  await app.wait(250);
  expect(app.count("id:palette")).toBe(0);
});
test("phone command palette clears the software keyboard", async () => {
  const app = await openPhone(fixture, {
    width: 390,
    height: 844,
    modules: { nsh: { keyboardFrame: { height: 300, duration: 0 } } },
  });
  if (!app) return;
  const panel = app.layout("id:palette")!;
  expect(panel.height).toBe(512);
  expect(panel.y).toBe(16);
  expect(panel.y + panel.height <= 544).toBe(true);
});
