// Pins the source Streamed story's reader-owned folds through immutable keyed updates.
import { expect, open, test } from "nsh/test";
test("Streamed retains an opened run through appended actions and completion", async () => {
  using app = await open("./fixtures/turn-stream-retention.tsx", { platform: "macos", width: 720, height: 800 });
  expect(app.accessibility("id:read:run")?.expanded).toBe(false);
  await app.press("id:read:run");
  await app.waitUntil(() => app.accessibility("id:read:run")?.expanded === true);
  for (let n = 0; n < 3; n++) {
    await app.press("Next");
    await app.waitUntil(() => app.shows("id:check"));
    expect(app.accessibility("id:read:run")?.expanded).toBe(true);
    expect(app.accessibility("id:stream:work")?.expanded).toBe(true);
    expect(app.layout("id:check")!.y).toBeGreaterThan(app.layout("id:edit")!.y);
  }
  await app.waitUntil(() => app.accessibility("id:stream:work")?.name === "Worked for 6m 12s");
  expect(app.shows("id:stream-answer")).toBe(true);
  expect(app.accessibility("id:read:run")?.name).toBe("Explored 1 file, edited 1, ran a command");
});

test("live run uses its current action when closed and completed counts when opened", async () => {
  using app = await open("./fixtures/turn-stream-retention.tsx", { platform: "macos", width: 720, height: 800 });
  expect(app.accessibility("id:read:run")?.name).toBe("Editing app.ts");
  expect(app.shows("id:edit")).toBe(false);
  await app.press("Next");
  expect(app.accessibility("id:read:run")?.name).toBe("Running acme check");
  expect(app.shows("id:check")).toBe(false);
  await app.press("id:read:run");
  await app.waitUntil(() => app.accessibility("id:read:run")?.expanded === true);
  expect(app.accessibility("id:read:run")?.name).toBe("Explored 1 file, edited 1");
  expect(app.shows("id:check")).toBe(true);
  expect(app.layout("id:check")!.y).toBeGreaterThan(app.layout("id:edit")!.y);
});
