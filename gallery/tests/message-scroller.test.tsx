// The scroll spike's scenarios, run against every view:
// Scroll kept by useFollowEnd and List kept natively by MessageScroller.
// Each scenario prints an EVIDENCE line with the numbers it saw; the checks
// are on the visible message and its offset, not only the scroll offset.
import { expect, open, test } from "nsh/test";
import { anchor, gapToEnd, place, status } from "./scroller/probe";

const entries = ["./scroller/App.tsx", "./scroller/FollowApp.tsx"];
// One point of slack: text measured in fractions, the Scroll's 1pt end marker.
const near = 1.5;

function evidence(entry: string, scenario: string, data: Record<string, unknown>) {
  console.log(`EVIDENCE ${JSON.stringify({ entry: entry.slice(2, -4), scenario, ...data })}`);
}

/** Runs `change` and reports how far the message at the top moved. */
async function keeps(app: Awaited<ReturnType<typeof open>>, change: () => Promise<void>) {
  const before = anchor(app);
  await change();
  await app.wait(200);
  const after = place(app, before.id);
  return {
    id: before.id,
    before: before.offset,
    after: after ? -after.top : null,
    moved: after ? -after.top - before.offset : null,
  };
}

for (const entry of entries) {
  test(`${entry} opens at the end`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    const gap = gapToEnd(app);
    evidence(entry, "opens at end", { gap, status: status(app) });
    expect(Math.abs(gap)).toBeLessThan(near);
  }, 120_000);

  test(`${entry} follows the end while content grows`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    const gaps: number[] = [];
    for (let i = 0; i < 5; i++) {
      await app.press("Stream 1");
      gaps.push(gapToEnd(app));
    }
    await app.press("Stream 20");
    for (let i = 0; i < 6; i++) {
      await app.wait(100);
      gaps.push(gapToEnd(app));
    }
    await app.wait(400);
    await app.press("Append");
    gaps.push(gapToEnd(app));
    await app.press("Fold visible"); // a code block opening at the end
    gaps.push(gapToEnd(app));
    evidence(entry, "follow end", { gaps: gaps.map((g) => Math.round(g * 10) / 10), status: status(app) });
    for (const g of gaps) expect(Math.abs(g)).toBeLessThan(near);
  }, 120_000);

  test(`${entry} stops following when scrolled up, resumes at the end`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    await app.scroll("id:viewport", -600);
    const away = await keeps(app, async () => {
      await app.press("Stream 20");
      await app.wait(900);
      await app.press("Append");
    });
    const gapAway = gapToEnd(app);
    // Back to the end by scrolling, then growth is followed again. A
    // bounded drag: on a real platform each point is part of a gesture.
    // The app's distance is from its last scroll event, so drag again until
    // the end is reached (a List measures rows as they come in).
    for (let i = 0; i < 6 && gapToEnd(app) > near; i++) {
      await app.scroll("id:viewport", Math.max(status(app).distance, 0) + 40);
    }
    await app.wait(200);
    const gapBack = gapToEnd(app);
    await app.press("Stream 20");
    await app.wait(900);
    const gapFollowing = gapToEnd(app);
    evidence(entry, "stop and resume", { away, gapAway, gapBack, gapFollowing, status: status(app) });
    expect(Math.abs(away.moved!)).toBeLessThan(near);
    expect(gapAway).toBeGreaterThan(100);
    expect(Math.abs(gapBack)).toBeLessThan(near);
    expect(Math.abs(gapFollowing)).toBeLessThan(near);
  }, 120_000);

  test(`${entry} keeps the visible message in place when history is prepended`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    await app.scroll("id:viewport", -900);
    const middle = await keeps(app, () => app.press("Prepend"));
    // At the very top, where loading history is triggered.
    // Unmeasured rows change the remaining distance during a native drag.
    for (let i = 0; i < 6 && status(app).y > near; i++) {
      await app.scroll("id:viewport", -(status(app).y + 200));
    }
    const atTop = await keeps(app, () => app.press("Prepend"));
    evidence(entry, "prepend", { middle, atTop, status: status(app) });
    expect(Math.abs(middle.moved!)).toBeLessThan(near);
    expect(atTop.before).toBeLessThan(near); // really at the top
    // The control entry shows the documented default: at its start, a List
    // without onLoadMoreAtStart shows the new rows instead.
    if (entry.includes("NoStart")) expect(Math.abs(atTop.moved!)).toBeGreaterThan(100);
    else expect(Math.abs(atTop.moved!)).toBeLessThan(near);
  }, 120_000);

  test(`${entry} keeps the reading position through later height changes`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    await app.scroll("id:viewport", -1500);
    const foldAbove = await keeps(app, () => app.press("Fold above"));
    const foldedAbove = status(app).folded;
    const foldVisible = await keeps(app, () => app.press("Fold visible"));
    const foldedVisible = status(app).folded;
    const rewrap = await keeps(app, () => app.press("Narrow"));
    const resize = await keeps(app, () => app.setViewport(600, 700));
    evidence(entry, "height changes", {
      foldAbove,
      foldedAbove,
      foldVisible,
      foldedVisible,
      rewrap,
      resize,
      status: status(app),
    });
    expect(Math.abs(foldAbove.moved!)).toBeLessThan(near);
    expect(Math.abs(foldVisible.moved!)).toBeLessThan(near);
    expect(Math.abs(rewrap.moved!)).toBeLessThan(near);
    expect(Math.abs(resize.moved!)).toBeLessThan(near);
  }, 120_000);

  test(`${entry} keeps the end through rewrap and resize while following`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    await app.press("Narrow");
    const gapNarrow = gapToEnd(app);
    await app.setViewport(600, 500);
    await app.wait(200);
    const gapResize = gapToEnd(app);
    evidence(entry, "end through rewrap", { gapNarrow, gapResize, status: status(app) });
    expect(Math.abs(gapNarrow)).toBeLessThan(near);
    expect(Math.abs(gapResize)).toBeLessThan(near);
  }, 120_000);

  test(`${entry} leaves no stale subscriptions on switch and unmount`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    const at = status(app).live;
    // A reply streams into acme while the reader goes to sam and back.
    await app.press("Stream 20");
    await app.press("Switch");
    await app.wait(100);
    const samBefore = anchor(app);
    await app.wait(900);
    const samAfter = place(app, samBefore.id)!;
    const onSam = status(app);
    for (let i = 0; i < 6; i++) await app.press("Switch");
    const afterSwitches = status(app);
    await app.press("Unmount");
    await app.press("Stream 20");
    await app.wait(900);
    const unmounted = status(app);
    evidence(entry, "switch and unmount", {
      liveAtOpen: at,
      onSam,
      samMoved: -samAfter.top - samBefore.offset,
      afterSwitches,
      unmounted,
    });
    expect(onSam.conversation).toBe("sam");
    expect(Math.abs(-samAfter.top - samBefore.offset)).toBeLessThan(near);
    expect(afterSwitches.live).toBe(at);
    expect(unmounted.live).toBe(0);
    expect(unmounted.stale).toBe(0);
  }, 120_000);
  test(`${entry} lands at the end after a drag past it over rows not measured yet`, async () => {
    const app = await open(entry, { width: 800, height: 700 });
    await app.wait(300);
    await app.scroll("id:viewport", -600);
    // While away, the last rows change: one grows, one is added (a List has
    // only its estimate for it).
    await app.press("Stream 20");
    await app.wait(900);
    await app.press("Append");
    // A drag well past the end, as a fling or a long trackpad swipe does.
    await app.scroll("id:viewport", Math.max(status(app).distance, 0) + 2000);
    await app.wait(500);
    const gapBack = gapToEnd(app);
    await app.press("Stream 20");
    await app.wait(900);
    const gapFollowing = gapToEnd(app);
    evidence(entry, "drag past end", { gapBack, gapFollowing, status: status(app) });
    // Headless can retain the difference between estimated and measured row height.
    // The next growth must re-pin it; macOS evidence should be exactly zero.
    expect(Math.abs(gapBack)).toBeLessThan(120);
    expect(Math.abs(gapFollowing)).toBeLessThan(near);
  }, 120_000);
}
