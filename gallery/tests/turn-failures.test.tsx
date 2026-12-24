// Pins source unresolved failures without erasing the failed call after a successful retry.
import { test, expect, open } from "nsh/test";
const start = () => open("./fixtures/turn-failures.tsx", { platform: "macos", width: 900, height: 1000 });
test("StepsCollapsed exposes unresolved failures on the closed work title", async () => {
  using app = await start();
  expect(app.accessibility("id:capped:work")?.name).toBe("Worked");
  expect(app.accessibility("id:capped:work")?.expanded).toBe(false);
  expect(app.accessibility("id:capped:work")?.description).toBe("1 failed");
  const badge = app.layout("id:capped:work:failures")!;
  const header = app.layout("id:capped:work:header")!;
  const title = app.layout("id:capped:work")!;
  expect(badge.x + badge.width).toBe(header.x + header.width);
  expect(badge.y + badge.height / 2).toBe(title.y + title.height / 2);
  expect(app.spanStyle("id:capped:work:failures >> text:1 failed").fontWeight).toBe(500);
  await app.press("id:capped:work");
  expect(app.shows("id:capped:work:failures")).toBe(false);
  expect(app.accessibility("id:read-1:run")?.name).toContain("1 failed");
  await app.press("id:capped:work");
  expect(app.shows("id:capped:work:failures")).toBe(true);
});
test("Done keeps the unresolved outcome when work opens", async () => {
  using app = await start();
  await app.press("id:capped:work");
  expect(app.accessibility("id:capped:work")?.name).toBe("Worked");
  expect(app.accessibility("id:read-1:run")?.name).toContain("1 failed");
  expect(app.shows("id:check")).toBe(false);
  await app.press("id:read-1:run");
  expect(app.shows("id:check")).toBe(true);
});
test("RunSummaryCapped keeps failures after omitted action totals", async () => {
  using app = await start();
  await app.press("id:capped:work");
  expect(app.accessibility("id:read-1:run")?.name).toBe(
    "Explored 2 files, edited 2, ran 3 commands and 3 other actions · 1 failed",
  );
});
test("StepsFailedOpened retains the failed outcome while grouped details are open", async () => {
  using app = await start();
  await app.press("id:capped:work");
  await app.press("id:read-1:run");
  expect(app.accessibility("id:read-1:run")?.expanded).toBe(true);
  expect(app.accessibility("id:read-1:run")?.name).toContain("1 failed");
  expect(app.texts()).toContain("Exit 1");
});
test("ResolvedFailure excludes the successful retry but keeps the failed row outcome", async () => {
  using app = await start();
  expect(app.accessibility("id:old:run")?.name).toBe("Edited a file, ran 2 commands");
  expect(app.accessibility("id:old")?.name).toContain("Exit 1");
});
test("a successful immutable retry resolves a trimmed command across a steer", async () => {
  using app = await start();
  await app.press("id:stream-retry:work");
  expect(app.accessibility("id:stream-retry:work")?.name).toBe("Worked");
  expect(app.accessibility("id:stream-retry:work")?.description).toBe("1 failed");
  await app.press("Finish retry");
  expect(app.accessibility("id:stream-retry:work")?.name).toBe("Worked");
  await app.press("id:stream-retry:work");
  expect(app.accessibility("id:retry-old")?.name).toContain("Exit 1");
});
