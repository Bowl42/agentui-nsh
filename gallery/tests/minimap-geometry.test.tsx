// Verifies native tick falloff, edge anchoring and accessible pointer/keyboard previews.
import { expect, open, test } from "nsh/test";
import { openPhone } from "./phone";
const start = () => open("./fixtures/minimap-geometry.tsx", { platform: "macos", width: 800, height: 600 });
test("Falloff anchors ticks to the outer edge and follows the hovered turn", async () => {
  using app = await start();
  for (const side of ["end", "start"]) {
    const boxes = Array.from({ length: 7 }, (_, i) => app.layout(`id:${side}:tick:turn-${i}`)!);
    // agentui's falloff: 24, 18, 14, 11, then 8 from the fifth row on.
    expect(boxes.map((b) => b.width)).toEqual([8, 8, 8, 11, 14, 18, 24]);
    const edge = (b: (typeof boxes)[number]) => (side === "start" ? b.x : b.x + b.width);
    for (const b of boxes) expect(edge(b)).toBe(edge(boxes[0]!));
  }
  await app.hover("id:end >> role:button[Turn 2]");
  expect(app.layout("id:end:tick:turn-2")!.width).toBe(24);
  await app.hover("id:outside");
  expect(app.layout("id:end:tick:turn-6")!.width).toBe(24);
});
test("Card opens the first-line preview on hover and keyboard focus", async () => {
  using app = await start();
  await app.hover("id:end >> role:button[Turn 2]");
  await app.waitUntil(() => app.texts().includes("release-notes.md, screenshot.png"));
  expect(app.texts()).toContain("The notes are ready; the screenshot shows the new map.");
  expect(app.texts().some((t) => t.includes("Consider the details"))).toBe(false);
  await app.hover("id:outside");
  await app.waitUntil(() => !app.texts().includes("release-notes.md, screenshot.png"));
  await app.press("id:end >> role:button[Turn 2]");
  expect(app.texts()).toContain("Selected turn-2");
  await app.waitUntil(() => app.texts().includes("release-notes.md, screenshot.png"));
  await app.type("id:outside", "");
  await app.waitUntil(() => !app.texts().includes("release-notes.md, screenshot.png"));
});
test("QuietAtRest halves tick lengths until a turn is hovered", async () => {
  using app = await start();
  expect(app.layout("id:quiet:tick:turn-6")!.width).toBe(12);
  await app.hover("id:quiet >> role:button[Turn 2]");
  expect(app.layout("id:quiet:tick:turn-2")!.width).toBe(24);
  await app.hover("id:outside");
  expect(app.layout("id:quiet:tick:turn-6")!.width).toBe(12);
});
test("OnTouchScreens omits the map on phone and pad", async () => {
  for (const idiom of ["phone", "pad"] as const) {
    using app = await openPhone("./fixtures/minimap-geometry.tsx", {
      width: idiom === "phone" ? 390 : 1024,
      height: 800,
      modules: { nsh: { platform: { idiom } } },
    });
    if (!app) return;
    expect(app.count("role:navigation")).toBe(0);
  }
});
