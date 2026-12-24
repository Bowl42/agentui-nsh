// Pins source event ordering, spacing and per-event overrides within AgentTurn.
import { test, expect, open } from "nsh/test";
const start = () => open("./fixtures/event-turn-stories.tsx", { width: 900, height: 1000, platform: "macos" });
test("InATurn keeps adjacent events close and separates subsequent prose", async () => {
  using app = await start();
  const a = app.layout("id:live-one:part")!,
    b = app.layout("id:live-two:part")!,
    said = app.layout("id:live-said:part")!,
    task = app.layout("id:live-task:part")!;
  expect(b.y).toBeGreaterThan(a.y);
  expect(b.y - a.y - a.height).toBeLessThanOrEqual(4);
  expect(said.y - b.y - b.height).toBeGreaterThanOrEqual(8);
  const words = app.layout("id:live-said:part >> text:Inspect the sample table.")!;
  expect(words.y - b.y - b.height).toBeGreaterThanOrEqual(12);
  expect(task.y).toBeGreaterThan(said.y + said.height);
});
test("InADoneTurn keeps only the trailing event above the answer and opens its report", async () => {
  using app = await start();
  expect(app.accessibility("id:done-events:work")?.expanded).toBe(false);
  expect(app.shows("id:done-one:part")).toBe(false);
  expect(app.shows("id:done-two:part")).toBe(false);
  expect(app.shows("id:done-task:part")).toBe(true);
  const event = app.layout("id:done-task:part")!;
  expect(app.layout("id:done-answer:part")!.y).toBeGreaterThan(event.y + event.height);
  await app.press("id:done-task:part >> role:button");
  expect(app.shows("id:done-task:part >> text:Sample relation missing")).toBe(true);
});
test("InATurnLabels merges turn defaults with the individual event override", async () => {
  using app = await start();
  expect(app.accessibility("id:label-failed:part >> role:group")?.name).toBe(
    "Sample job Check sample Needs review 14:41",
  );
  expect(app.accessibility("id:label-stopped:part >> role:group")?.name).toBe("Sample job Reindex sample Paused 14:44");
});
test("Monitor is a passive 28pt pill inset twelve points from its column", async () => {
  using app = await start();
  const pill = app.layout("id:monitor")!,
    column = app.layout("id:monitor-column")!;
  expect(pill.height).toBe(28);
  expect(column.x - pill.x).toBe(12);
  expect(pill.width).toBeLessThan(column.width);
  expect(app.accessibility("id:monitor")?.role).toBe("group");
  expect(app.count("id:monitor >> role:button")).toBe(0);
  expect(app.spanStyle("id:monitor >> text:Monitor").color).not.toBe(
    app.spanStyle("id:monitor >> text:Acme progress").color,
  );
  expect(app.viewStyle("id:monitor")?.backgroundColor).toBeTruthy();
});
test("LongLine contains the pill and preserves time after the truncated title", async () => {
  using app = await start();
  const pill = app.layout("id:long-event")!,
    column = app.layout("id:narrow")!,
    time = app.layout("id:long-event >> text:14:33")!;
  expect(pill.x + pill.width).toBeLessThanOrEqual(column.x + column.width);
  expect(pill.x).toBeGreaterThanOrEqual(column.x - 12.5);
  expect(time.width).toBeGreaterThan(1);
  expect(time.x + time.width).toBeLessThanOrEqual(pill.x + pill.width);
  expect(pill.height).toBe(28);
});
