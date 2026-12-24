// Drives the native handle responder; the caller commits order only after release.
import { test, open, expect } from "nsh/test";
test("DragReorder previews a dashed slot and commits the caller order on release", async () => {
  const app = await open("./fixtures/composer-queue.tsx", { width: 900, height: 700, platform: "macos" });
  await app.press("3 more");
  const first = app.layout("id:queue:one")!;
  const next = app.layout("id:queue:two")!;
  // agentui moves a row once its middle passes the next row's middle: a point past one row.
  const by = next.y - first.y + 1;
  let held = true;
  try {
    await app.dragAndHold("label:Move message 1", { x: 0, y: by });
  } catch (error) {
    if (
      (error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED" &&
      !String(error).includes("`dragAndHold` runs headless")
    )
      throw error;
    held = false;
    await app.drag("label:Move message 1", { x: 0, y: by });
  }
  if (held) {
    expect(app.shows("id:queue:drop-slot")).toBe(true);
    expect(app.shows("id:queue:actions:one")).toBe(false);
    // The 8pt lift is a paint transform. The two layout boxes stay aligned.
    expect(Math.round(app.layout("id:queue:one")!.x - app.layout("id:queue:two")!.x)).toBe(0);
    expect(app.texts()).toContain("Order: one,two,three,four");
    await app.drop();
  }
  await app.waitFor("Order: two,one,three,four");
  expect(app.shows("id:queue:drop-slot")).toBe(false);
  expect(app.shows("id:queue:actions:one")).toBe(true);
});
