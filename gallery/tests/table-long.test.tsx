// Source Long play checks the last native cell is selected and revealed without mounting all rows.
import { test, open, expect } from "nsh/test";
test("TableViewer Long: Shift End selects and reveals the last cell of five thousand rows", async () => {
  using app = await open("./fixtures/table-long.tsx", { platform: "macos", width: 1000, height: 700 });
  expect(app.texts()).toContain("5,000 rows · 2 columns · CSV");
  expect(app.count("role:row") < 80).toBe(true);
  await app.press("role:cell[row 1]");
  await app.keyboard.press("shift+end");
  expect(app.texts()).toContain("Row 5000 · count");
  expect(app.count("role:cell[row 5000]")).toBe(1);
});
