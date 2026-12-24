// Source footer checks use native geometry, computed opacity and independently activated facts.
import { expect, open, test } from "nsh/test";
import { openPhone } from "./phone";
import { isHeadless } from "./target";
const start = () => open("./fixtures/turn-footer-stories.tsx", { platform: "macos", width: 760, height: 620 });
test("FooterCopied keeps its hovered acknowledgement visible after copying", async () => {
  using app = await start();
  await app.hover("id:copy");
  await app.waitFor("id:copy:hint");
  expect(app.texts()).toContain("Copy");
  await app.press("id:copy");
  await app.waitFor("role:button[Copied as Markdown]");
  await app.waitFor("id:copy:hint >> text:Copied as Markdown");
  expect(app.clipboard()).toBe("The example checks passed.");
  expect(app.count("id:copy:hint")).toBe(1);
  await app.keyboard.press("escape");
  await app.waitFor("id:copy:hint", { state: "gone" });
});
test("FooterDetails keeps the time hint separate from the details card", async () => {
  using app = await start();
  await app.hover("text:12:04");
  await app.waitFor("id:time:hint");
  expect(app.texts()).toContain("Saturday, Nov 8 · 12:04:03");
  expect(app.count("role:dialog")).toBe(0);
  expect(app.viewStyle("id:facts")?.backgroundColor).toBeUndefined();
  expect(app.viewStyle("id:time")?.backgroundColor).toBeDefined();
  await app.hover("id:below");
  await app.waitFor("id:time:hint", { state: "gone" });
  await app.press("id:facts");
  await app.waitFor("$0.04");
  expect(app.texts()).toContain("18.2k");
  expect(app.texts()).toContain("12.0k cached");
  expect(app.shows("role:group[Tokens]")).toBe(true);
  expect(app.spanStyle("text:Tokens").fontSize).toBe(11);
  expect(app.spanStyle("text:Tokens").fontWeight).toBe(500);
  const content = app.layout("role:dialog[This turn]")!,
    section = app.layout("role:group[Tokens]")!;
  expect(app.layout("text:Input")!.x - content.x).toBe(12);
  expect(section.x - content.x).toBe(0);
  expect(section.width - content.width).toBe(0);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/turn-footer-details-${scheme}.png`);
    }
  await app.keyboard.press("escape");
  await app.waitFor("$0.04", { state: "gone" });
  await app.keyboard.press("enter");
  await app.waitFor("$0.04");
});

test("Footer aligns the icon and final fact with its message column", async () => {
  using app = await start();
  const column = app.layout("id:column")!;
  expect(app.layout("id:copy:icon")!.x).toBe(column.x);
  const time = app.layout("text:12:04")!;
  expect(Math.abs(time.x + time.width - column.x - column.width)).toBeLessThan(1);
  await app.press("Retry");
  expect(app.texts()).toContain("Retries 1, alternatives 0, hidden 0");
  expect(app.shows("Branch from here")).toBe(true);
  await app.press("Narrow footer");
  await app.waitUntil(() => app.layout("id:copy")?.height === 40);
  expect(app.layout("id:copy:icon")!.width).toBe(20);
  // agentui keeps -ms-3 as the icon grows from 16 to 20 inside a 40pt button.
  expect(app.layout("id:copy")!.x).toBe(app.layout("id:column")!.x - 12);
  expect(app.layout("id:copy:icon")!.x).toBe(app.layout("id:column")!.x - 2);
});

test("Footer uses 40 point touch targets while retaining 16 point icon alignment", async () => {
  using app = await openPhone("./fixtures/turn-footer-stories.tsx", { width: 760, height: 620 });
  if (!app) return;
  for (const name of ["Copy", "Retry", "Branch from here"]) {
    const box = app.layout(`role:button[${name}]`)!;
    expect(box.width).toBe(40);
    expect(box.height).toBe(40);
  }
  expect(app.layout("id:copy:icon")!.width).toBe(16);
  expect(app.layout("id:copy:icon")!.x).toBe(app.layout("id:column")!.x);
});

test("FooterRetry invokes only the alternative with a plain compact hint", async () => {
  using app = await start();
  const retry = app.layout("id:retry")!;
  expect(app.layout("role:button[More ways to retry]")!.width).toBe(24);
  await app.press("More ways to retry");
  await app.waitFor("role:menu");
  expect(app.layout("role:menu")!.width).toBe(288);
  expect(app.layout("role:menu")!.x).toBe(app.layout("role:button[More ways to retry]")!.x);
  expect(app.spanStyle("text:Faster").fontSize).toBe(12);
  // agentui's item holds its hint (a DropdownMenuShortcut), which its name includes.
  await app.press("role:menuitem[Atlas lite Faster]");
  expect(app.texts()).toContain("Retries 0, alternatives 1, hidden 0");
});
test("FooterMore exposes its icon action and compact actionable menu", async () => {
  using app = await start();
  const more = app.layout("id:more")!;
  expect(app.layout("id:more:icon")!.width).toBe(16);
  await app.press("id:more");
  await app.waitFor("role:menu");
  expect(app.shows("id:more:hint")).toBe(false);
  const menu = app.layout("role:menu")!,
    item = app.layout("role:menuitem[Hide this turn]")!;
  expect(menu.width).toBe(256);
  expect(item.x - menu.x).toBe(4);
  expect(app.layout("text:Hide this turn")!.x - item.x).toBe(8);
  expect(app.spanStyle("text:Hide this turn").fontSize).toBe(13);
  expect(more.x - menu.x).toBe(0);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/footer-more-${scheme}.png`);
    }
  await app.press("role:menuitem[Hide this turn]");
  expect(app.texts()).toContain("Retries 0, alternatives 0, hidden 1");
});
