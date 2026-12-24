// Usage source plays verify range persistence, parallel data and keyboard tooltip values.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/chart-usage.tsx";
test("usage range switches from hourly to daily rows and stays selected on a second press", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.count("role:table[Usage 24h] >> role:row")).toBe(25);
  expect(app.texts()).toContain("2,400");
  for (const label of ["12 PM", "7 PM", "3 AM", "11 AM"]) expect(app.count(`id:usage-axis >> text:${label}`)).toBe(1);
  await app.hover("id:usage-plot");
  expect(app.accessibility("id:usage-plot")?.value).toContain("calls");
  expect(app.accessibility("id:usage-plot")?.value).toContain("Total:");
  await app.press("role:button[7d]");
  expect(app.count("role:table[Usage 7d] >> role:row")).toBe(8);
  expect(app.accessibility("role:button[7d]")?.pressed).toBe("true");
  await app.press("role:button[7d]");
  expect(app.accessibility("role:button[7d]")?.pressed).toBe("true");
  expect(app.count("role:table[Usage 7d] >> role:row")).toBe(8);
});
test("usage keyboard reaches the plot and moves calls and total readouts", async () => {
  const app = await open(fixture, { platform: "macos" });
  for (let n = 0; n < 10 && app.viewStyle("id:usage-plot")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:usage-plot")?.opacity).toBe(0.75);
  await app.keyboard.press("home");
  expect(app.accessibility("id:usage-plot")?.value).toContain("2 calls");
  expect(app.accessibility("id:usage-plot")?.value).toContain("Total: 2,400");
  const before = app.accessibility("id:usage-plot")?.value;
  await app.keyboard.press("right");
  expect(app.accessibility("id:usage-plot")?.value).not.toBe(before);
  expect(app.accessibility("id:usage-plot")?.value).toContain("9 calls");
  expect(app.count("id:usage-tooltip")).toBe(1);
});
test("empty usage replaces the plot and table with explanatory copy", async () => {
  const app = await open(fixture);
  await app.press("role:button[Empty range]");
  expect(app.shows("text:No usage yet")).toBe(true);
  expect(app.shows("text:Calls in this range show here.")).toBe(true);
  expect(app.count("role:table")).toBe(0);
  expect(app.count("id:usage-plot")).toBe(0);
});
