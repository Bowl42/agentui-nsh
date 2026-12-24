// Pins the source command output, no-answer, duration and lazy-step disclosure stories.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/turn-output-stories.tsx", { width: 900, height: 1000 });
test("CommandOutputTruncated puts the missing-start note before expanded output", async () => {
  using app = await start();
  expect(app.texts()).not.toContain("Earlier output not shown");
  await app.press("id:cut-start-turn >> role:button[Show 2 earlier lines]");
  const texts = app.texts();
  expect(texts).toContain("Earlier output not shown");
  expect(texts).toContain("1\n2\n3\n4\n5\n6");
  expect(texts.indexOf("Earlier output not shown")).toBeLessThan(texts.indexOf("1\n2\n3\n4\n5\n6"));
});
test("CommandOutputTruncatedEnd keeps the missing-end note after output", async () => {
  using app = await start();
  const texts = app.texts();
  expect(texts).toContain("Later output not shown");
  expect(texts).toContain("1\n2");
  expect(texts.indexOf("Later output not shown")).toBeGreaterThan(texts.indexOf("1\n2"));
});
test("CommandNoOutput labels only the completed empty command", async () => {
  using app = await start();
  expect(app.count("id:empty-done-turn >> text:No output")).toBe(1);
  expect(app.count("id:empty-running-turn >> text:No output")).toBe(0);
});
test("CommandOutputLoading announces fetching without an empty-output message", async () => {
  using app = await start();
  expect(app.shows("id:loading-output-turn >> role:group[Loading output…]")).toBe(true);
  expect(app.count("id:loading-output-turn >> text:No output")).toBe(0);
});
test("CommandActions copies the exact command and expands independently", async () => {
  using app = await start();
  await app.press("id:actions-turn >> role:button[Show 2 earlier lines]");
  expect(app.texts()).toContain("Read config\nRead cache\nCheck one\nCheck two\nPASS\ntypecheck");
  await app.press("id:actions:command >> role:button[Copy command]");
  expect(app.clipboard()).toBe("acme check --all 2>&1 | head -5");
  await app.press("id:actions-turn >> role:button[Expand]");
  expect(app.texts()).toContain("Expanded actions; loads 0; retries 0");
});
test("StepsLoading exposes three skeleton rows and a duration title", async () => {
  using app = await start();
  expect(app.shows("role:group[Loading steps]")).toBe(true);
  expect(app.accessibility("id:steps-loading:work")?.name).toBe("Worked for 12s");
  for (let i = 0; i < 3; i++) expect(app.layout(`id:steps-loading:loading:line:${i}`)!.height).toBe(20);
  expect(app.count("id:steps-loading:loading:line:3")).toBe(0);
});
test("StepsDeferred requests no work until the closed trigger opens", async () => {
  using app = await start();
  expect(app.texts()).toContain("Expanded none; loads 0; retries 0");
  await app.press("id:steps-deferred:work");
  expect(app.texts()).toContain("Expanded none; loads 1; retries 0");
});
test("StepsLoadFailed exposes the alert and invokes Retry once", async () => {
  using app = await start();
  expect(app.shows("id:steps-failed >> role:alert")).toBe(true);
  expect(app.texts()).toContain("Could not load the steps");
  await app.press("id:steps-failed >> role:button[Retry]");
  expect(app.texts()).toContain("Expanded none; loads 0; retries 1");
});
test("NoAnswer keeps a lone command visible without a run summary", async () => {
  using app = await start();
  expect(app.accessibility("id:empty-done-turn:work")?.expanded).toBe(true);
  expect(app.shows("id:empty-done")).toBe(true);
  expect(app.count("id:empty-done:run")).toBe(0);
});
test("NoDuration omits duration punctuation from the work title", async () => {
  using app = await start();
  expect(app.accessibility("id:empty-done-turn:work")?.name).toBe("Worked");
});
