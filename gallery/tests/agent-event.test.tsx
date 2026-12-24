// Event reports open only on demand and report their disclosure state.
import { expect, open, test } from "nsh/test";
test("agent event report opens and closes with native disclosure semantics", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:agent-event");
  expect(app.accessibility("id:event:report")?.expanded).toBe(false);
  expect(app.texts()).not.toContain("The example report is ready.");
  await app.press("id:event:report");
  expect(app.accessibility("id:event:report")?.expanded).toBe(true);
  expect(app.texts()).toContain("The example report is ready.");
  expect(app.texts()).toContain("12 steps · 2m");
  await app.press("id:event:report");
  expect(app.texts()).not.toContain("The example report is ready.");
  expect(app.texts()).toContain("Changes 2");
});
const story = () => open("./fixtures/event-stories.tsx", { platform: "macos", width: 1000, height: 1000 });
test("TaskReport opens its table with cost metadata below the trigger", async () => {
  using app = await story();
  expect(app.accessibility("id:report")?.expanded).toBe(false);
  expect(app.count("role:table")).toBe(0);
  expect(app.accessibility("id:report")?.name).not.toContain("38 tools");
  await app.press("id:report");
  expect(app.accessibility("id:report")?.expanded).toBe(true);
  expect(app.count("role:table")).toBe(1);
  expect(app.texts()).toContain("38 tools · 4m");
  const report = app.layout("role:table")!,
    trigger = app.layout("id:report")!;
  expect(report.y).toBeGreaterThan(trigger.y + trigger.height);
  await app.press("id:report");
  expect(app.accessibility("id:report")?.expanded).toBe(false);
  expect(app.count("role:table")).toBe(0);
});
test("TaskFailed keeps failure ink neutral and its report actionable", async () => {
  using app = await story();
  expect(app.accessibility("id:failed")?.name).toContain("Failed");
  expect(app.spanStyle("id:failed >> text:Failed").color).toBe(
    app.spanStyle("id:failed >> text:Background task").color,
  );
  await app.press("id:failed");
  expect(app.texts()).toContain("Sample relation missing");
});
test("TaskStopped keeps cost on its passive event line", async () => {
  using app = await story();
  expect(app.accessibility("id:stopped")?.role).toBe("group");
  expect(app.accessibility("id:stopped")?.name).toContain("Stopped");
  expect(app.count("id:stopped >> text:4 tools · 22s")).toBe(1);
});
test("WakeUp names the source and supplied event title", async () => {
  using app = await story();
  expect(app.accessibility("id:wake")?.name).toBe("Wake-up Check the sample build 15:00");
});
test("Labels replace the event source and failure words", async () => {
  using app = await story();
  expect(app.accessibility("id:labels")?.name).toBe("Sample task Check records Needs review 14:41");
});
test("BetweenTurns retains one standalone wake event between answers", async () => {
  using app = await story();
  expect(app.count("id:between-event")).toBe(1);
  const before = app.layout("text:Check again later.")!,
    event = app.layout("id:between-event")!,
    after = app.layout("text:The sample passed.")!;
  expect(event.y).toBeGreaterThanOrEqual(before.y + before.height);
  expect(after.y).toBeGreaterThanOrEqual(event.y + event.height);
});
