// Design review: flat projects retain source h-8 pitch and quiet trailing counts.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const headless = await isHeadless();
// On the Rust sidebar: project rows use `sidebar-row:<id>`.
test("Flat sidebar projects have 32 point pitch and subtle 12 point counts", async () => {
  const app = await open("fixtures/shell-design-density.tsx", { platform: "macos", width: 1000, height: 800 });
  const rows = ["one", "two", "three"].map((id) => app.layout(`id:sidebar-row:${id}`)!);
  expect(rows[0].height).toBe(32);
  expect(rows[1].y - rows[0].y).toBe(32);
  expect(rows[2].y - rows[1].y).toBe(32);
  if (headless) expect(app.spanStyle("text:1").fontSize).toBe(12);
});
