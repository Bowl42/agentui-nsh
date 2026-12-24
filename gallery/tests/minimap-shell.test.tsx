// Verifies caller-owned shell placement and real keyed message jumps without DOM registration.
import { expect, open, test } from "nsh/test";
const start = (width = 1440) => open("./fixtures/minimap-shell.tsx", { platform: "macos", width, height: 900 });
test("Default selects a turn and scrolls its keyed message into view", async () => {
  using app = await start();
  await app.waitUntil(() => app.accessibility("role:button[Turn 12]")?.selected === true);
  expect(app.count("id:map >> role:button")).toBe(14);
  await app.press("role:button[Turn 3]");
  await app.waitUntil(() => app.accessibility("role:button[Turn 3]")?.selected === true);
  const viewport = app.layout("id:messages")!;
  const row = app.layout("id:message:turn-2")!;
  expect(row.y).toBeGreaterThanOrEqual(viewport.y - 1);
  expect(row.y + row.height).toBeLessThanOrEqual(viewport.y + viewport.height + 1);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:button[Turn 4]")!.selected).toBe(true);
});
test("InAgentApp keeps the map below details and beside the message column", async () => {
  using app = await start();
  const map = app.layout("id:map")!,
    details = app.layout("id:details")!,
    column = app.layout("id:column")!,
    body = app.layout("id:body")!;
  expect(map.y - details.y - details.height).toBe(12);
  expect(map.x).toBeGreaterThanOrEqual(column.x + column.width);
  expect(map.y + map.height).toBeLessThanOrEqual(body.y + body.height);
  expect(app.shows("role:button[Failed: Turn 5]")).toBe(true);
});
test("InAgentAppCardClosed lets the map occupy the closed details space", async () => {
  using app = await start();
  const before = app.layout("id:map")!.y;
  await app.press("role:button[Details]");
  expect(app.count("role:region[Details]")).toBe(0);
  expect(app.layout("id:map")!.y).toBe(before - 140);
});
test("InAgentAppAtStart keeps the map between sidebar and message column", async () => {
  using app = await start();
  await app.press("Switch side");
  const map = app.layout("id:map")!,
    column = app.layout("id:column")!,
    sidebar = app.layout("id:sidebar")!;
  expect(map.x).toBeGreaterThanOrEqual(sidebar.x + sidebar.width);
  expect(map.x + map.width).toBeLessThanOrEqual(column.x);
  await app.hover("role:button[Turn 3]");
  await app.waitUntil(() => app.texts().includes("Acme reply 3"));
});
test("Narrow hides the map when the shell has no spare margin", async () => {
  using app = await start(900);
  expect(app.count("role:navigation[Conversation map]")).toBe(0);
});

test("AtStart opens turn previews and direction hints towards the conversation", async () => {
  using app = await start();
  await app.press("Switch side");
  const map = app.layout("id:map")!,
    column = app.layout("id:column")!;
  expect(map.x + map.width).toBeLessThanOrEqual(column.x);
  await app.hover("role:button[Turn 3]");
  await app.waitFor("id:map:preview");
  expect(app.layout("id:map:preview")!.x).toBeGreaterThanOrEqual(map.x + map.width);
  await app.hover("role:button[Details]");
  await app.waitUntil(() => !app.shows("id:map:preview"));
  expect(app.enabled("role:button[Previous turn]")).toBe(true);
  await app.hover("role:button[Previous turn]");
  await app.wait(200);
  await app.waitFor("id:map:direction-hint");
  expect(app.layout("id:map:direction-hint")!.x).toBeGreaterThanOrEqual(map.x + map.width);
});
