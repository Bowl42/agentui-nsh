// Replays changes within the footer rather than the standalone changes provider.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
import { openPhone } from "./phone";
const start = () => open("./fixtures/changes-in-footer.tsx", { platform: "macos", width: 800, height: 900 });
test("InTheFooter discloses its card between the answer and footer with keyboard parity", async () => {
  using app = await start();
  expect(app.accessibility("id:changes")!.expanded).toBe(false);
  expect(app.shows("role:region[3 files changed]")).toBe(false);
  expect(app.viewStyle("id:changes")!.backgroundColor).toBeUndefined();
  expect(app.spanStyle("text:3 files changed").fontSize).toBe(app.spanStyle("text:09:55").fontSize);
  expect(app.spanStyle("text:3 files changed").color).toBe(app.spanStyle("text:09:55").color);
  expect(app.texts()).toContain("+3 −3");
  await app.press("id:changes");
  await app.waitFor("role:region[3 files changed]");
  expect(app.texts()).toContain("Changed: true");
  const answer = app.layout("id:answer")!,
    card = app.layout("role:region[3 files changed]")!;
  expect(card.y).toBeGreaterThan(answer.y + answer.height);
  expect(card.y + card.height).toBeLessThan(app.layout("id:footer")!.y);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/changes-in-footer-${scheme}.png`);
    }
  await app.press("id:changes");
  expect(app.texts()).toContain("Changed: false");
  for (let i = 0; i < 6; i++) await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.accessibility("id:changes")!.expanded === true);
  await app.keyboard.press("space");
  await app.waitUntil(() => app.accessibility("id:changes")!.expanded === false);
});
test("InTheFooterOneFile keeps the filename out of its summary and folds to twelve lines", async () => {
  using app = await start();
  await app.press("One file");
  expect(app.accessibility("id:changes")!.name).toContain("1 file changed");
  expect(app.accessibility("id:changes")!.name).not.toContain("app.ts");
  await app.press("id:changes");
  // agentui's fold bar says its words and the length in two spans: the button is named by both.
  await app.waitFor("role:button[Show all 30 lines]");
  for (let i = 1; i <= 12; i++) expect(app.texts()).toContain(`line ${i}`);
  expect(app.texts()).not.toContain("line 13");
  await app.press("role:button[Show all 30 lines]");
  await app.waitFor("role:button[Show less 30 lines]");
});
test("InTheFooterPhone truncates the changes words before the retained timestamp", async () => {
  using app = await openPhone("./fixtures/changes-in-footer.tsx", { width: 422, height: 900 });
  if (!app) return;
  await app.press("Phone width");
  await app.waitUntil(() => app.layout("id:footer")!.height === 40);
  expect(app.texts()).not.toContain("Atlas");
  const time = app.layout("text:09:55")!,
    trigger = app.layout("id:changes")!,
    footer = app.layout("id:footer")!;
  expect(trigger.x + trigger.width).toBeLessThanOrEqual(time.x);
  expect(time.x + time.width).toBeLessThanOrEqual(footer.x + footer.width + 1);
  expect(app.accessibility("id:changes")!.name).toContain("Changed 3 files in this turn of the conversation");
  await app.press("id:changes", { position: { x: trigger.width / 2, y: -8 } });
  await app.waitUntil(() => app.accessibility("id:changes")!.expanded === true);
});
