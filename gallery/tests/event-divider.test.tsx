// Ports passive event alignment, long title hints, divider actions and compaction states.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const entry = "fixtures/event-divider.tsx";
test("Monitor centers icon source and time in its passive rounded pill", async () => {
  using app = await open(entry, { platform: "macos", width: 800, height: 700 });
  const pill = app.layout("id:monitor")!,
    column = app.layout("id:column")!;
  expect(pill.height).toBe(28);
  expect(column.x - pill.x).toBe(12);
  expect(app.layout("id:monitor:icon")!.x).toBe(column.x);
  for (const selector of ["id:monitor:icon", "id:monitor >> text:Monitor", "id:monitor >> text:14:32"]) {
    const part = app.layout(selector)!;
    expect(Math.abs(part.y + part.height / 2 - pill.y - pill.height / 2)).toBeLessThan(1);
  }
  expect(app.accessibility("id:monitor")?.role).toBe("group");
  expect(app.count("id:monitor >> role:button")).toBe(0);
  expect(app.spanStyle("id:monitor >> text:Monitor").color).not.toBe(app.spanStyle("text:Acme progress").color);
  expect(app.viewStyle("id:monitor")!.backgroundColor).toBeTruthy();
});
test("LongLine keeps one title line and the timestamp inside its column and shows the full hover hint", async () => {
  using app = await open(entry, { platform: "macos", width: 800, height: 700 });
  const pill = app.layout("id:long")!,
    column = app.layout("id:narrow")!,
    title = app.layout("id:long:title")!,
    time = app.layout("id:long >> text:14:33")!;
  expect(pill.x + pill.width).toBeLessThanOrEqual(column.x + column.width + 1);
  expect(title.height).toBe(20);
  expect(title.x + title.width).toBeLessThanOrEqual(time.x);
  await app.hover("id:long");
  await app.wait(700);
  expect(app.texts().filter((text) => text.includes("Acme deployment:")).length).toBeGreaterThan(1);
});
test("Default divider action invokes its callback and Compaction keeps only the running row busy", async () => {
  using app = await open(entry, { platform: "macos", width: 800, height: 700 });
  await app.press("id:summary");
  expect(app.texts()).toContain("Opened 1");
  expect(app.texts()).toContain("Yesterday");
  for (const id of ["done", "running", "failed"]) {
    expect(!!app.accessibility(`id:${id}`)?.busy).toBe(id === "running");
    expect(app.layout(`id:${id}:icon`)!.width).toBe(12);
    expect(app.viewStyle(`id:${id}:icon`)!.effectiveOpacity).toBe(1);
  }
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/event-divider-${scheme}.png`);
    }
});
