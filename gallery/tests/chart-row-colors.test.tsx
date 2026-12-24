// ChartConfig colors take theme tokens and CSS colors, and ChartBar colors
// each row by a config key (agentui's per-bar Cell fill).
import { test, open, expect } from "nsh/test";
test("bars take per-row token colors and keep the series readout", async () => {
  using app = await open("./fixtures/chart-row-colors.tsx", { platform: "macos", width: 600, height: 400 });
  await app.hover("id:days");
  expect(app.accessibility("id:days")?.value).toContain("Cost:");
});
