// Source read-only connection selection, clipped addresses and phone stacking.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
// On the Rust ConnectionListItem: a row is named by its text, as agentui's
// button (its label, then its status's facts), not the TSX library's "label, status".
const start = () => open("./fixtures/connection-details.tsx", { platform: "macos", width: 800, height: 700 });
test("Default selects a read-only connection with its whole name and recovery notice", async () => {
  const app = await start();
  expect(app.accessibility("role:button[acme Available · Checked 1h ago]")?.selected).toBe(true);
  await app.press("role:button[acme service in the second floor rack Rejected · Checked 1h ago]");
  expect(app.accessibility("role:button[acme service in the second floor rack Rejected · Checked 1h ago]")?.selected).toBe(true);
  expect(app.shows("role:header[acme service in the second floor rack]")).toBe(true);
  expect(app.shows("Enter its key again")).toBe(true);
  expect(app.shows("Masked credential")).toBe(true);
  expect(app.shows("role:textbox")).toBe(false);
  expect(app.shows("Unknown · Checked 1h ago · May be out of date")).toBe(true);
  expect(app.shows("Off · Checked 1h ago")).toBe(true);
});
test("OnAPhone places the list above the selected details", async () => {
  const app = await openPhone("./fixtures/connection-details.tsx", { width: 390, height: 844 });
  if (!app) return;
  const list = app.layout("id:list")!,
    details = app.layout("id:details")!;
  expect(details.y >= list.y + list.height).toBe(true);
  expect(details.x + details.width <= 390).toBe(true);
});

test("Addresses offers expansion only for the clipped address and retains both copy actions", async () => {
  const app = await start();
  await app.waitUntil(() => app.count("label:Show the whole address") === 1);
  const address =
    "https://example.com/api/very-long-service-name/another-long-segment/models?region=example&revision=latest";
  const short = app.layout(`text:${address}`)!;
  await app.press("Show the whole address");
  expect(app.accessibility("label:Show less")?.expanded).toBe(true);
  const whole = app.layout(`text:${address}`)!;
  expect(whole.height > short.height).toBe(true);
  expect(app.count("label:Copy address")).toBe(2);
  await app.press("Show less");
  expect(app.count("label:Show the whole address")).toBe(1);
});
