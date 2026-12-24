// Verifies source translated navigation labels and hidden navigation for content that fits.
import { expect, open, test } from "nsh/test";
test("Labels names navigation directions and failed turns", async () => {
  using app = await open("./fixtures/minimap-labels.tsx", { platform: "macos" });
  expect(app.shows("role:navigation[Turn navigation]")).toBe(true);
  for (const name of ["Earlier turn", "Later turn", "Unsuccessful: Turn 2"])
    expect(app.shows(`id:map >> role:button[${name}]`)).toBe(true);
});
test("Fits omits map controls when the conversation does not overflow", async () => {
  using app = await open("./fixtures/minimap-labels.tsx", { platform: "macos" });
  expect(app.shows("id:fits")).toBe(false);
  expect(app.count("role:navigation")).toBe(1);
});
