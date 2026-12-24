// The label stays the accessible name whatever the tooltip shows.
import { test, open, expect } from "nsh/test";

test("IconButton keeps its label as the name when the tooltip is replaced or removed", async () => {
  const app = await open("./fixtures/icon-button-tooltip.tsx", { platform: "macos", width: 400, height: 200 });
  for (const id of ["default", "feedback", "none", "failed"]) {
    expect(app.accessibility(`id:${id}`)?.name).toBe("Copy");
  }
  expect(app.texts()).toContain("Copied");
});
