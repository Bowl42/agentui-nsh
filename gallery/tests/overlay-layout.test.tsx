// Overlay title and tool composition follows the source host-row and facts stories.
// Rust ViewerFrame/ViewerOverlay follow agentui (`src/components/viewer.tsx:1553-1693`, af666c4):
// the titlebar row is `viewer-toolbar` (`viewer-name` + `viewer-facts`) and the dock combines
// tools, actions, download and more into one `viewer-dock-tools` island (as in overlay-islands).
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/overlay-layout.tsx",
  options = { width: 900, height: 700, platform: "macos" as const };
test("ViewerOverlay FactsInRow: title facts share one header and download lives in the dock", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Open]");
  expect(app.count("id:viewer-overlay-bar")).toBe(0);
  expect(app.count("role:button[Close]")).toBe(1);
  expect(app.accessibility("id:viewer-facts")!.name).toBe("1600 × 900 · PNG");
  const header = app.layout("id:viewer-toolbar")!,
    facts = app.layout("id:viewer-facts")!,
    dock = app.layout("id:viewer-dock")!,
    download = app.layout("role:button[Download]")!;
  expect(header.height).toBe(44);
  expect(facts.y >= header.y && facts.y + facts.height <= header.y + header.height).toBe(true);
  expect(download.y >= dock.y && download.y + download.height <= dock.y + dock.height).toBe(true);
  expect(app.count("role:button[More]")).toBe(0);
});
for (const own of [false, true])
  test(`ViewerOverlay ${own ? "InASystemRowOwnRow" : "InASystemRow"}: native host offsets reserve the status area`, async () => {
    using app = await open(fixture, options);
    await app.press("role:button[System row]");
    if (own) await app.press("role:button[Own row]");
    await app.press("role:button[Open]");
    const row = app.layout(own ? "id:viewer-overlay-bar" : "id:viewer-toolbar")!,
      close = app.layout("role:button[Close]")!;
    expect(row.height).toBe(52);
    expect(app.layout("id:viewer-overlay-items-top")!.height).toBe(52);
    expect(close.x + close.width <= row.x + row.width - 120).toBe(true);
    expect(Math.abs(close.y + close.height / 2 - (row.y + 8 + 44 / 2)) <= 1).toBe(true);
  });
test("ViewerOverlay TitleRowAndDock: tools remain centered between content and composer", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Open]");
  const dock = app.layout("id:viewer-dock")!,
    content = app.layout("id:viewer-content")!,
    message = app.layout("id:message")!,
    island = app.layout("id:viewer-dock-tools")!,
    zoom = app.layout("role:button[Zoom 100%]")!,
    action = app.layout("role:button[Show in library]")!;
  expect(dock.y >= content.y + content.height).toBe(true);
  expect(dock.y + dock.height <= message.y).toBe(true);
  expect(zoom.y).toBe(action.y);
  expect(island.height).toBe(36);
  expect(Math.abs(island.x + island.width / 2 - (content.x + content.width / 2)) <= 1).toBe(true);
});

test("ViewerOverlay OverTitlebar: title clears window controls and strip begins below the row", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[System row]");
  await app.press("role:button[Open]");
  const name = app.layout("id:viewer-name")!,
    row = app.layout("id:viewer-toolbar")!,
    top = app.layout("id:viewer-overlay-items-top")!;
  expect(name.x >= 80).toBe(true);
  expect(top.height).toBe(row.height);
  expect(app.layout("role:button[Image]")!.y >= top.y + top.height).toBe(true);
});

test("ViewerOverlay Default: full-window shared frame strip selection composer and focus return", async () => {
  using app = await open(fixture, options);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  const dialog = app.layout("role:dialog[Image]")!;
  expect(dialog.x).toBe(0);
  expect(dialog.y).toBe(0);
  expect(dialog.width).toBe(900);
  expect(dialog.height).toBe(700);
  expect(app.layout("id:viewer-toolbar")!.height).toBe(44);
  expect(app.count("role:button[Close]")).toBe(1);
  for (const name of ["Image", "Second", "Third"]) expect(app.count(`role:button[${name}]`)).toBe(1);
  await app.press("role:button[Second]");
  expect(app.count("role:dialog[Second]")).toBe(1);
  // agentui (`src/components/viewer.tsx:1561-1573`, af666c4): `viewer-name` wraps both the name
  // and inline `ViewerFacts` (`"second.png 1600 × 900 · PNG"`).
  expect(app.accessibility("id:viewer-name")!.name).toContain("second.png");
  const stage = app.layout("id:viewer-overlay-stage")!,
    composer = app.layout("id:message")!;
  expect(stage.y + stage.height <= composer.y).toBe(true);
  await app.press("role:button[Close]");
  expect(app.count("role:dialog")).toBe(0);
  await app.keyboard.press("enter");
  expect(app.count("role:dialog[Second]")).toBe(1);
});
