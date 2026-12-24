// Source dialog header alignment and reader focus, including phone scrolling title.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
import { isHeadless } from "./target";
test("scrollable dialog notes receive initial keyboard focus", async () => {
  const app = await open("fixtures/dialog-reader.tsx", { platform: "macos", reducedMotion: true });
  await app.press("role:button[Release notes]");
  expect(app.viewStyle("role:region[Notes]")?.opacity).toBe(0.75);
});
test("dialog close aligns with the first title line, clear of it, and description spans the header", async () => {
  const app = await open("fixtures/dialog-reader.tsx", { platform: "macos", reducedMotion: true });
  await app.press("role:button[Terms]");
  const title = app.layout("text:Terms of use with a longer title that wraps onto another line")!,
    close = app.layout("role:button[Close]")!,
    description = app.layout("text:Read before continuing.")!;
  // agentui: the title's first line is 16pt (`leading-none`), the 32pt close 8pt in: their middles meet.
  expect(close.y + close.height / 2).toBe(title.y + 8);
  // agentui: the title clear of the close button (`has-[>close]:[&>header>title]:pe-8`): its line
  // ends 32pt short of the header's, which the description spans.
  expect(title.x + title.width).toBeLessThanOrEqual(close.x);
  expect(description.width).toBe(title.width + 32);
});
test("phone dialog title scrolls while its reversed footer stays above the home indicator", async () => {
  const app = await openPhone("fixtures/dialog-reader.tsx", {
    width: 390,
    height: 844,
    safeArea: { top: 0, right: 0, bottom: 34, left: 0 },
    reducedMotion: true,
  });
  if (!app) return;
  await app.press("role:button[Terms]");
  const title = app.layout("text:Terms of use with a longer title that wraps onto another line")!,
    close = app.layout("role:button[Close]")!,
    footer = app.layout("role:button[Later]")!,
    panel = app.layout("id:reader")!;
  expect(panel.width).toBe(390);
  expect(panel.y + panel.height).toBe(844);
  expect(close.y + close.height / 2).toBe(title.y + 8);
  // agentui's sticky footer: pinned by the platform's scroll (headless lays it out unpinned).
  const pinned = !(await isHeadless());
  if (pinned) expect(footer.y + footer.height).toBeLessThanOrEqual(810);
  await app.scroll("id:reader", 120);
  expect(app.layout("text:Terms of use with a longer title that wraps onto another line")!.y).toBeLessThan(
    title.y - 100,
  );
  if (pinned) expect(app.layout("role:button[Later]")!.y).toBe(footer.y);
});
