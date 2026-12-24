// Source Basic keyboard/AX contract, alignment geometry and constrained scrollable popup.
// agentui's PopoverContent is the scrolling popup itself: its test id is the popup's, not a
// separate body's (the TSX library's `:body`).
import { test, open, expect } from "nsh/test";
test("named popover keyboard opening announces description and restores trigger", async () => {
  const app = await open("fixtures/popover-variants.tsx", { platform: "macos", reducedMotion: true });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:dialog[Run details]")?.description).toBe("Finished using three tools.");
  expect(app.accessibility("id:basic-trigger")?.expanded).toBe(true);
  expect(app.viewStyle("id:basic")?.opacity).toBe(0.75);
  await app.keyboard.press("escape");
  expect(app.count("role:dialog[Run details]")).toBe(0);
  expect(app.viewStyle("id:basic-trigger")?.opacity).toBe(0.75);
  expect(app.accessibility("id:basic-trigger")?.expanded).toBe(false);
});
test("popover start center and end align with their trigger edges", async () => {
  const app = await open("fixtures/popover-variants.tsx", { platform: "macos", reducedMotion: true });
  for (const align of ["start", "center", "end"]) {
    await app.press(`id:trigger:${align}`);
    const trigger = app.layout(`id:trigger:${align}`)!,
      popup = app.layout(`text:Aligned ${align}`)!;
    if (align === "start") expect(popup.x - 12).toBe(trigger.x);
    if (align === "center") expect(popup.x - 12 + 80).toBe(trigger.x + trigger.width / 2);
    if (align === "end") expect(popup.x - 12 + 160).toBe(trigger.x + trigger.width);
    await app.keyboard.press("escape");
  }
});
test("oversized popover stays within the viewport and scrolls its notes", async () => {
  const app = await open("fixtures/popover-variants.tsx", {
    platform: "macos",
    width: 700,
    height: 420,
    reducedMotion: true,
  });
  await app.press("role:button[Long notes]");
  const body = app.layout("id:large")!,
    first = app.layout("text:Note 1: Review the workspace settings before continuing.")!;
  expect(body.x).toBeGreaterThanOrEqual(0);
  expect(body.x + body.width).toBeLessThanOrEqual(700);
  expect(body.y + body.height).toBeLessThanOrEqual(420);
  await app.scroll("id:large", 150);
  expect(app.layout("text:Note 1: Review the workspace settings before continuing.")!.y).toBeLessThan(first.y);
});

import { openPhone } from "./phone";
test("phone popover centers its handle and dismisses by handle drag", async () => {
  const app = await openPhone("fixtures/popover-variants.tsx", { width: 390, height: 844, reducedMotion: true });
  if (!app) return;
  await app.press("id:basic-trigger");
  const handle = app.layout("label:Resize sheet")!;
  expect(handle.x + handle.width / 2).toBe(195);
  expect(handle.y).toBeGreaterThan(600);
  await app.drag("label:Resize sheet", { x: 0, y: 120 });
  expect(app.count("label:Resize sheet")).toBe(0);
});
