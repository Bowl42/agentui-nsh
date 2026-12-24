// Native selection requires AppKit; headless selectAll does not emit selection events.
// Run from gallery: node ../scripts/test-selection.ts
import { test, open, expect } from "nsh/test";
test("native selection action receives text and clears the toolbar", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:selection-actions");
  await app.press("role:button[Select example]");
  await app.waitFor("role:toolbar[Selection actions]");
  expect(app.count("role:toolbar[Selection actions]")).toBe(1);
  await app.keyboard.press("escape");
  expect(app.count("role:toolbar[Selection actions]")).toBe(0);
  await app.press("role:button[Select example]");
  await app.waitFor("role:toolbar[Selection actions]");
  await app.press("role:button[Quote]");
  expect(app.count("role:toolbar[Selection actions]")).toBe(0);
  expect(app.texts().some((text) => text.startsWith("Quote: Select a few words"))).toBe(true);
});

test("TooLong shows its limit message and offers no Quote action", async () => {
  const app = await open("./fixtures/selection-limit.tsx", { platform: "macos", width: 640, height: 400 });
  await app.press("Select example");
  await app.waitFor("Selection is too long to quote");
  expect(app.shows("role:toolbar[Selection actions]")).toBe(true);
  expect(app.shows("role:button[Quote]")).toBe(false);
});

test("OutsideRegion ignores outside and cross-boundary native selections", async () => {
  const app = await open("./fixtures/selection-outside.tsx", { width: 700, height: 500, platform: "macos" });
  await app.press("Select outside");
  expect(app.shows("role:toolbar[Selection actions]")).toBe(false);
  await app.press("Select across boundary");
  expect(app.shows("role:toolbar[Selection actions]")).toBe(false);
  await app.press("Select inside");
  await app.waitFor("role:toolbar[Selection actions]");
});

test("ManyRegions changes only the active native action surface among two hundred stable regions", async () => {
  const app = await open("./fixtures/selection-many.tsx", { platform: "macos", width: 700, height: 500 });
  await app.press("Read mounts");
  await app.waitFor("Mounts 200");
  await app.press("Select answer 121");
  await app.waitFor("role:toolbar[Selection actions]");
  expect(app.count("role:toolbar[Selection actions]")).toBe(1);
  await app.press("Select answer 8");
  await app.waitFor("role:toolbar[Selection actions]");
  expect(app.count("role:toolbar[Selection actions]")).toBe(1);
  await app.press("Quote");
  await app.waitFor("Answer 8, a few words to select.");
  await app.press("Read mounts");
  await app.waitFor("Mounts 200");
});

// Native ViewRef has selectAll/clearSelection, but no arbitrary text-range getter/setter.
test("Escape dismisses and same-text reselection restores Tab and arrow action activation", async () => {
  const app = await open("./fixtures/selection-escape.tsx", { platform: "macos", width: 640, height: 400 });
  await app.press("Select paragraph");
  await app.waitFor("role:toolbar[Selection actions]");
  await app.keyboard.press("escape");
  expect(app.shows("role:toolbar[Selection actions]")).toBe(false);
  await app.press("Select paragraph");
  await app.waitFor("role:toolbar[Selection actions]");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.waitFor("Focus: Quote");
  await app.press("Select paragraph");
  await app.waitFor("role:toolbar[Selection actions]");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.keyboard.press("enter");
  await app.waitFor("Focus: Explain");
  await app.press("Select paragraph");
  await app.waitFor("role:toolbar[Selection actions]");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.keyboard.press("escape");
  expect(app.shows("role:toolbar[Selection actions]")).toBe(false);
});
