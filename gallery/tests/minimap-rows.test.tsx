// Checks section/mark falloff and navigation controls returning from the quiet state.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/minimap-rows.tsx", { platform: "macos", width: 600, height: 500 });
test("Falloff counts section and mark rows between the pointer and active turn", async () => {
  using app = await start();
  await app.hover("role:button[Summary]");
  // agentui's falloff: 24, 18, 14, 11, then 8.
  const expected: [string, number][] = [
    ["one", 18],
    ["one:section:0", 18],
    ["one:section:1", 14],
    ["mark", 11],
    ["last", 8],
  ];
  for (const [key, width] of expected) expect(app.layout(`id:rows:tick:${key}`)!.width).toBe(width);
  expect(app.layout("id:rows:tick:failed")!.width).toBe(6);
  await app.press("role:button[Summary]");
  expect(app.accessibility("role:button[Summary]")!.selected).toBe(true);
  expect(app.accessibility("role:button[Turn 1]")!.selected).toBe(false);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:button[Risks]")!.selected).toBe(true);
});
test("QuietAtRest hides navigation controls until pointer or focus enters the rail", async () => {
  using app = await start();
  expect(app.viewStyle("id:rows:next")!.opacity).toBe(0);
  expect(app.layout("id:rows:tick:last")!.width).toBe(12);
  await app.hover("id:rows");
  expect(app.viewStyle("id:rows:next")!.opacity).toBe(0.5);
  expect(app.layout("id:rows:tick:last")!.width).toBe(24);
  await app.hover("id:outside");
  expect(app.viewStyle("id:rows:next")!.opacity).toBe(0);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:rows:next")!.opacity).toBe(0.5);
  await app.type("id:outside", "");
  expect(app.viewStyle("id:rows:next")!.opacity).toBe(0);
});
