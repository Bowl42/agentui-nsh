// Reads where things are, from the test's side: the app's own status line,
// and the layout the platform reports, which is the ground truth.
import { expect } from "nsh/test";

type App = Awaited<ReturnType<typeof import("nsh/test").open>>;

export type Status = {
  conversation: string;
  anchor: string | null;
  offset: number | null;
  y: number;
  contentHeight: number;
  distance: number;
  following: boolean;
  corrections?: number;
  reveals?: number;
  folded?: string;
  last: string;
  live: number;
  stale: number;
};

export function status(app: App): Status {
  const line = app.texts().find((t) => t.startsWith("status "));
  if (!line) throw new Error("no status line on screen");
  return JSON.parse(line.slice("status ".length));
}

/** Where a message's top is, relative to the viewport's top (negative: above it). */
export function place(app: App, id: string) {
  const viewport = app.layout("id:viewport");
  const row = app.layout(`id:${id}`);
  if (!viewport || !row) return null;
  return { top: row.y - viewport.y, bottom: row.y + row.height - (viewport.y + viewport.height), height: row.height };
}

/** The visible message at the top of the viewport and how far the viewport starts into it, checked against layout. */
export function anchor(app: App) {
  const s = status(app);
  if (!s.anchor) throw new Error(`no anchor: ${JSON.stringify(s)}`);
  const p = place(app, s.anchor);
  if (!p) throw new Error(`anchor ${s.anchor} has no layout`);
  // The anchor really is at the top: it starts at or above the viewport and ends below its top.
  expect(p.top).toBeLessThanOrEqual(0.5);
  expect(p.top + p.height).toBeGreaterThan(0);
  return { id: s.anchor, offset: -p.top };
}

/** How far the last message's bottom is past the viewport's bottom (0: at the end, positive: below it). */
export function gapToEnd(app: App) {
  const s = status(app);
  const p = place(app, s.last);
  // A List recycles rows far from the viewport: no layout means far below it.
  if (!p) return Number.POSITIVE_INFINITY;
  return p.bottom;
}
