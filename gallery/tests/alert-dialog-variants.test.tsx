// Source compact Cancel focus, media presentation and overflowing confirmation checks.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const fixture = "fixtures/alert-dialog-variants.tsx";
test("small alert caps its width and initially focuses Cancel", async () => {
  const app = await open(fixture, { platform: "macos", width: 800, height: 360, reducedMotion: true });
  await app.press("role:button[Small]");
  await app.waitFor("role:alertdialog[Allow the agent to run tools?]");
  await app.wait(200);
  expect(app.layout("id:alert")!.width).toBe(320);
  expect(app.viewStyle("id:cancel")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.count("role:alertdialog")).toBe(0);
});
test("media alert preserves its named confirmation and action footer", async () => {
  const app = await open(fixture, { platform: "macos", width: 800, height: 360, reducedMotion: true });
  await app.press("role:button[With media]");
  await app.waitFor("role:alertdialog[Connect accessory?]");
  await app.wait(200);
  // agentui: AlertDialogMedia spans the header's rows, the title beside it (`col-start-2`, 16pt
  // apart): 16 + 40 + 16 from the panel's edge, the description under the title.
  const title = app.layout("text:Connect accessory?")!,
    media = app.layout("id:media")!,
    panel = app.layout("id:alert")!;
  expect(media.x - panel.x).toBe(16);
  expect(title.x - panel.x).toBe(72);
  const words = app.layout("text:Allow this action in the workspace?")!;
  expect(words.x).toBe(title.x);
  expect(words.y).toBe(title.y + title.height + 8);
  // agentui's footer: the surface's 16pt gap plus its own 8pt above the buttons.
  expect(app.layout("id:cancel")!.y - (words.y + words.height)).toBe(24);
  expect(app.accessibility("role:alertdialog[Connect accessory?]")?.description).toBe(
    "Allow this action in the workspace?",
  );
  await app.press("id:cancel");
  expect(app.count("role:alertdialog")).toBe(0);
});
// agentui: the alert's own content scrolls, its footer sticky at its foot (pinned by the platform's
// scroll: checked on a development host, the headless engine lays it out unpinned).
test("tall alert scrolls its description while Cancel stays inside the short window", async () => {
  const app = await open(fixture, { platform: "macos", width: 800, height: 360, reducedMotion: true });
  await app.press("role:button[Reset]");
  const pinned = !(await isHeadless());
  const panel = app.layout("id:alert")!,
    footer = app.layout("id:cancel")!,
    before = app.layout("text:Reset the workspace?")!.y;
  expect(panel.y + panel.height).toBeLessThanOrEqual(344);
  if (pinned) expect(footer.y + footer.height).toBeLessThanOrEqual(344);
  await app.scroll("id:alert", 200);
  expect(app.layout("text:Reset the workspace?")!.y).toBeLessThan(before);
  if (pinned) expect(app.layout("id:cancel")!.y).toBe(footer.y);
  await app.press("id:cancel");
  expect(app.count("role:alertdialog")).toBe(0);
});
