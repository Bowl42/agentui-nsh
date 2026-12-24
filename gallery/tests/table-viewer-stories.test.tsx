// TableViewer Filter story verifies native row counts rather than matching text alone.
import { test, open, expect } from "nsh/test";
test("TableViewer Filter: only matching rows remain and clearing restores all rows", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 800 });
  await app.press("id:page:table-viewer");
  // On the Rust viewer agentui's row numbers are a fixed column: the native table exposes the
  // fixed and the scrolling part of each row, the header's too.
  expect(app.count("role:row")).toBe(8);
  await app.press("role:button[Filter rows]");
  await app.type("id:table-filter", "EXAMPLE");
  expect(app.count("role:row")).toBe(4);
  expect(app.texts()).toContain("example");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  expect(app.count("role:row")).toBe(8);
});
