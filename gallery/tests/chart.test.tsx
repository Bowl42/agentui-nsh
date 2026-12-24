// Verifies agentui chart readouts through nsh's real hover, keyboard and reactive data path.
import { expect, open, test } from "nsh/test";
test("chart arrows move formatted tooltip and accessible readout", async () => {
  const app = await open("fixtures/chart.tsx");
  await app.press("Focus chart");
  await app.keyboard.press("home");
  expect(app.accessibility("id:plot")?.value).toBe("January, Runs: 12 units");
  expect(app.shows("text:12 units")).toBe(true);
  await app.keyboard.press("right");
  expect(app.accessibility("id:plot")?.value).toBe("February, Runs: 24 units");
  await app.keyboard.press("end");
  expect(app.accessibility("id:plot")?.value).toBe("March, Runs: 36 units");
});
test("chart config and shortened or empty data leave no stale readout", async () => {
  const app = await open("fixtures/chart.tsx");
  await app.press("Change labels");
  await app.press("Focus chart");
  await app.keyboard.press("end");
  expect(app.accessibility("id:plot")?.value).toBe("March, Executions: 36 units");
  await app.press("Short range");
  await app.press("Focus chart");
  await app.keyboard.press("home");
  expect(app.accessibility("id:plot")?.value).toBe("January, Executions: 12 units");
  await app.press("Clear data");
  expect(app.accessibility("id:plot")?.value ?? "").toBe("");
  expect(app.shows("text:12 units")).toBe(false);
});
test("chart pointer resolves a series row and a pie category", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:chart");
  expect(app.accessibility("id:chart-bar")?.label).toBe("bar chart");
  expect(app.shows("text:No data available")).toBe(true);
  await app.hover("id:chart-line");
  expect(app.accessibility("id:chart-line")?.value).toContain("Runs:");
  await app.hover("id:chart-pie");
  expect(app.accessibility("id:chart-pie")?.value).toContain(":");
});
