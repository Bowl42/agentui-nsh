// agentui's ChartTooltipContent and ChartLegendContent on nsh-base's plot: labels from the config,
// values grouped as toLocaleString, the tooltip following the keyboard's row.
import { expect, open, test } from "nsh/test";
test("chart tooltip shows the hovered row's series by their config labels", async () => {
  const app = await open("fixtures/chart-agentui.tsx", { platform: "macos" });
  expect(app.texts()).toContain("Desktop");
  expect(app.texts()).toContain("Mobile");
  await app.press("Focus chart");
  await app.keyboard.press("right");
  await app.keyboard.press("right");
  expect(app.shows("text:February")).toBe(true);
  expect(app.shows("text:3,050")).toBe(true);
  expect(app.shows("text:200")).toBe(true);
});
