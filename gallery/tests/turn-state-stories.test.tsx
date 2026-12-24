// Pins source lifecycle semantics while keeping unimplemented visual details in parity.
import { test, expect, open } from "nsh/test";
const start = () => open("./fixtures/turn-state-stories.tsx", { width: 900, height: 1000, clock: { time: 100000 } });
test("Conversation restores reader-selected work and run folds after remount", async () => {
  using app = await start();
  await app.press("id:persist:work");
  await app.press("id:persist-a:run");
  await app.press("Toggle messages");
  expect(app.shows("id:persist:work")).toBe(false);
  await app.press("Toggle messages");
  expect(app.accessibility("id:persist:work")?.expanded).toBe(true);
  expect(app.accessibility("id:persist-a:run")?.expanded).toBe(true);
  expect(app.shows("id:persist-b")).toBe(true);
});
test("Pending advances elapsed time each second while between steps", async () => {
  using app = await start();
  expect(app.accessibility("id:pending:work")?.name).toBe("Working · 12s");
  await app.clock!.runFor(1000);
  expect(app.accessibility("id:pending:work")?.name).toBe("Working · 13s");
  expect(app.count("id:pending >> role:progressbar")).toBe(1);
});
test("RunningReconnecting suspends the command spinner before and after opening detail", async () => {
  using app = await start();
  expect(app.count("id:reconnecting >> role:progressbar")).toBe(0);
  await app.press("id:connected-command");
  expect(app.accessibility("id:connected-command")?.expanded).toBe(true);
  expect(app.count("id:reconnecting >> role:progressbar")).toBe(0);
  expect(app.texts()).toContain("Running acme check");
});
test("Reconnecting replaces the between-step spinner and transitions to disconnected", async () => {
  using app = await start();
  expect(app.count("id:between >> role:progressbar")).toBe(0);
  expect(app.shows("id:between >> role:group[Reconnecting 2/5]")).toBe(true);
  await app.press("Go offline");
  expect(app.shows("id:between >> role:group[Disconnected]")).toBe(true);
  expect(app.count("id:between >> role:progressbar")).toBe(0);
});
test("WaitingStoppedFailed retains action details and terminal duration labels", async () => {
  using app = await start();
  expect(app.texts()).toContain("Wants to run acme check");
  expect(app.texts()).toContain("Waiting for you");
  expect(app.accessibility("id:stopped:work")?.name).toBe("Stopped after 2m 03s");
  expect(app.accessibility("id:failed:work")?.name).toBe("Failed after 1m 40s");
  for (const id of ["waiting", "stopped", "failed"]) expect(app.count(`id:${id} >> role:progressbar`)).toBe(0);
  expect(app.texts()).toContain("Exit 1");
});
test("Decided excludes decisions from command totals and toggles retained request details", async () => {
  using app = await start();
  expect(app.accessibility("id:decision-command:run")?.name).toBe("Ran 2 commands");
  expect(app.accessibility("id:decision-command:run")?.expanded).toBe(true);
  expect(app.texts()).toContain("Once · by you");
  expect(app.spanStyle("text:Denied acme clean").color).toBe(app.spanStyle("text:Allowed acme publish").color);
  await app.press("Allowed acme publish");
  expect(app.texts()).toContain("acme publish --dry-run");
  await app.press("Allowed acme publish");
  expect(app.texts()).not.toContain("acme publish --dry-run");
  await app.press("id:decided:work");
  expect(app.shows("text:Allowed acme publish")).toBe(true);
  expect(app.shows("text:Denied acme clean")).toBe(true);
});
