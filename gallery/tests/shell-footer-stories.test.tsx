// Source unfolded footer plays cover wrapping, a single menu and larger text without isolated actions.
import { test, open, expect, type App } from "nsh/test";
import { isHeadless } from "./target";
const tabletTest = (await isHeadless()) ? test : test.skip;
const areas = (app: App) =>
  ["Chat", "Files", "Search", "Jobs", "Settings"].map((name) =>
    app.layout(`role:navigation[Areas] >> role:button[${name}]`)!,
  );
const modules = { nsh: { platform: { os: "ios", idiom: "pad" } } };
tabletTest("Screens UnfoldedManyAreas keeps five wide areas over the app footer buttons", async () => {
  const app = await open("fixtures/shell-footer-stories.tsx", { platform: "ios", width: 690, height: 880, modules });
  const boxes = areas(app);
  for (let i = 0; i < boxes.length; i++) {
    expect(boxes[i].width).toBeGreaterThanOrEqual(40);
    expect(boxes[i].y).toBe(boxes[0].y);
    if (i) expect(boxes[i].x).toBeGreaterThanOrEqual(boxes[i - 1].x + boxes[i - 1].width);
  }
  expect(app.layout("role:button[Theme]")!.y).toBeGreaterThanOrEqual(boxes[0].y + boxes[0].height);
});
tabletTest("Screens UnfoldedFooterMenu keeps More beside the five compact areas", async () => {
  const app = await open("fixtures/shell-footer-menu.tsx", { platform: "ios", width: 690, height: 880, modules });
  const boxes = areas(app),
    last = boxes[4],
    more = app.layout("role:button[More]")!;
  for (const b of boxes) expect(b.width).toBeGreaterThanOrEqual(32);
  expect(more.x).toBeGreaterThanOrEqual(last.x + last.width);
  expect(more.y).toBeLessThan(last.y + last.height);
  await app.press("role:button[More]");
  expect(app.count("role:menuitem[Theme]")).toBe(1);
});
tabletTest("Screens UnfoldedFooterMenuLargeText keeps area and menu rows coherent at 125 percent", async () => {
  const app = await open("fixtures/shell-footer-large-text.tsx", {
    platform: "ios",
    width: 838,
    height: 945,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" }, fontScale: 1.25 } },
  });
  expect(app.spanStyle("text:Text scale: 1.25")!.fontSize).toBe(17.5);
  const boxes = areas(app),
    last = boxes[4],
    more = app.layout("role:button[More]")!;
  for (const b of boxes) expect(b.y).toBe(boxes[0].y);
  if (more.y < last.y + last.height) expect(more.x).toBeGreaterThanOrEqual(last.x + last.width);
  else expect(Math.abs(more.x + more.width - last.x - last.width)).toBeLessThanOrEqual(1);
});
