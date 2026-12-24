// Meter colors use the live theme; parts and long lists remain inside the popup.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/usage-meter-details.tsx", { platform: "macos", width: 800, height: 700 });
test("Tones retains warning and destructive values and theme fills through the breakdown", async () => {
  const app = await start();
  expect(app.accessibility("label:Near")?.value).toBe("85%, near the limit");
  expect(app.accessibility("label:Reached")?.value).toBe("Limit reached");
  expect(app.viewStyle("id:near-bar:graphic:fill")?.backgroundColor).toBe(
    app.viewStyle("id:warning-probe")?.backgroundColor,
  );
  expect(app.viewStyle("id:at-bar:graphic:fill")?.backgroundColor).toBe(
    app.viewStyle("id:destructive-probe")?.backgroundColor,
  );
  await app.press("id:context");
  expect(app.viewStyle("id:context:meter:graphic:fill")?.backgroundColor).toBe(
    app.viewStyle("id:warning-probe")?.backgroundColor,
  );
});
test("Quiet uses muted foreground independently of warning and destructive fills", async () => {
  const app = await start();
  expect(app.viewStyle("id:quiet-bar:graphic:fill")?.backgroundColor).toBe(
    app.viewStyle("id:quiet-probe")?.backgroundColor,
  );
  expect(app.viewStyle("id:quiet-bar:graphic:fill")?.backgroundColor).not.toBe(
    app.viewStyle("id:near-bar:graphic:fill")?.backgroundColor,
  );
  expect(app.layout("id:quiet:graphic")!.width).toBe(16);
});
test("Breakdown retains ordered rows and four proportional category parts", async () => {
  const app = await start();
  await app.press("id:tokens");
  expect(app.accessibility("role:progressbar[Tokens]")?.value).toBe("62k of 200k");
  const labels = ["Instructions", "Messages", "Tool results", "Files", "Free"];
  const ys = labels.map((label) => app.layout("text:" + label)!.y);
  expect(ys.every((y, i) => i === 0 || y > ys[i - 1]!)).toBe(true);
  for (const value of ["3.1k", "41.2k", "14.6k", "138k"]) expect(app.shows("text:" + value)).toBe(true);
  const width = app.layout("id:usage:parts")!.width;
  for (const [i, amount] of [3100, 41200, 14600, 3100].entries())
    expect(Math.abs(app.layout(`id:usage:part:${i}`)!.width / width - amount / 200000) < 0.01).toBe(true);
  await app.keyboard.press("escape");
  expect(app.shows("id:usage:parts")).toBe(false);
  await app.keyboard.press("enter");
  await app.waitFor("id:usage:parts");
});
test("BreakdownCrowded scrolls its rows while keeping title and footer within the window", async () => {
  const app = await start();
  await app.press("Crowded");
  await app.press("id:tokens");
  const rows = app.layout("id:tokens:rows")!,
    footer = app.layout("text:Older messages are summarised near the limit.")!;
  // agentui's rows scroll once the popover reaches the room it has (no 256-point cap, the TSX
  // library's): they end above the footer.
  expect(rows.y + rows.height <= footer.y).toBe(true);
  expect(rows.x >= 0 && rows.x + rows.width <= 800).toBe(true);
  expect(footer.y + footer.height <= 700).toBe(true);
  await app.scroll("id:tokens:rows", 2000);
  await app.waitFor("text:Tool result 60");
  const last = app.layout("text:Tool result 60")!;
  expect(last.y + last.height <= rows.y + rows.height + 1).toBe(true);
  expect(app.layout("text:Older messages are summarised near the limit.")!.y).toBe(footer.y);
});
test("BarInComposer preserves the plan bar size and the smaller quiet context bar", async () => {
  const app = await start();
  expect(app.layout("id:plan:graphic")!.width).toBe(48);
  expect(app.layout("id:plan:graphic")!.height).toBe(6);
  expect(app.viewStyle("id:plan:graphic:fill")?.backgroundColor).toBe(
    app.viewStyle("id:warning-probe")?.backgroundColor,
  );
  // agentui's composer draws a breakdown's bar 22 points wide in its toolbar (`w-5.5`; the TSX
  // library's `graphicClass` gave 24).
  expect(app.layout("id:own:graphic")!.width).toBe(22);
  expect(app.viewStyle("id:own:graphic:fill")?.backgroundColor).toBe(app.viewStyle("id:quiet-probe")?.backgroundColor);
});
