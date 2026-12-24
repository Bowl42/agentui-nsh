// Source Dialog full width cap, system-row desktop/phone clearance and short-phone footer.
import { test, open, expect } from "nsh/test";
import { openPhone } from "./phone";
// agentui: a full dialog fills the window 2rem in; a host's system row is agentui's CSS variables
// (`--agent-app-titlebar`), not a prop (the TSX library's `systemTop` is port-only).
test("full dialog fills the window 2rem in and centres a maximum width", async () => {
  const app = await open("./fixtures/dialog-constraints.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:system");
  await app.wait(200);
  let panel = app.layout("id:dialog")!;
  expect(panel.x).toBe(32);
  expect(panel.y).toBe(32);
  expect(panel.y + panel.height).toBe(768);
  expect(app.layout("role:button[Close]")!.y >= 32).toBe(true);
  await app.press("role:button[Close]");
  await app.wait(200);
  await app.press("id:capped");
  await app.wait(200);
  panel = app.layout("id:dialog")!;
  expect(panel.width).toBe(768);
  expect(panel.x).toBe((1100 - 768) / 2);
  expect(panel.y).toBe(32);
  expect(panel.height).toBe(736);
});
// agentui: on a phone a full dialog is the whole screen, its close 8pt below the safe area's top
// (none here) and its content 16pt below it.
test("full phone dialog keeps its title and close below the status band", async () => {
  const app = await openPhone("./fixtures/dialog-constraints.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("id:system");
  await app.wait(200);
  const panel = app.layout("id:dialog")!;
  expect(panel.y).toBe(0);
  expect(panel.height).toBe(844);
  expect(app.layout("role:button[Close]")!.y).toBe(8);
  expect(app.layout("text:Release notes")!.y >= 16).toBe(true);
});
test("short phone dialog puts footer actions side by side", async () => {
  const app = await openPhone("./fixtures/dialog-constraints.tsx", { width: 568, height: 320 });
  if (!app) return;
  await app.press("id:short");
  await app.wait(200);
  const later = app.layout("id:later")!,
    accept = app.layout("id:accept")!;
  expect(later.y).toBe(accept.y);
  expect(accept.x > later.x).toBe(true);
  expect(accept.y + accept.height <= 320).toBe(true);
});
