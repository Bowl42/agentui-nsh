// Source StatusColumn play: all five marks keep the same horizontal position.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const headless = await isHeadless();
// On the Rust sidebar, agentui's: a row is named by its title and its mark's
// label (no " · "), and the time column is at least `min-w-9` with its text at its end, not
// measured to the widest time (the TSX library's): a time wider than that ("2 hours") moves its
// own row's mark, the others stay in a column, every time ends on one line.
test("Sidebar StatusColumn reserves equal time space when a row has no time", async () => {
  const app = await open("fixtures/sidebar-status-columns.tsx", { platform: "macos", width: 1000, height: 800 });
  const rows = ["Check deploy Running", "Check cache Running", "Translate example Failed", "No time kept Running"];
  const first = app.layout(`role:button[${rows[0]}] >> role:image`)!.x;
  for (const row of rows) expect(app.layout(`role:button[${row}] >> role:image`)!.x).toBe(first);
  const end = (t: string) => app.layout(`role:navigation >> text:${t}`)!;
  const now = end("now");
  for (const t of ["1m", "2 hours", "1d"]) expect(end(t).x + end(t).width).toBe(now.x + now.width);
  expect(app.layout("role:button[Review limits Needs you] >> role:image")!.x).toBeLessThan(first);
});

test("Sidebar RunningRow uses current-row emphasis and a named busy mark", async () => {
  const app = await open("fixtures/sidebar-status-columns.tsx", { platform: "macos", width: 1000, height: 800 });
  expect(app.accessibility("role:button[Current example]")?.selected).toBe(true);
  expect(app.accessibility("role:button[Check deploy Running] >> role:image[Running]")?.busy).toBe(true);
  if (headless) {
    const running = app.spanStyle("text:Check deploy"),
      current = app.spanStyle("text:Current example");
    expect(running.color).toBe(current.color);
    expect(running.fontSize).toBe(14);
  }
});
