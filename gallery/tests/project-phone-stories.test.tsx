// Ports phone project facts plays; phone idiom is headless until an iOS host is verified.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
const shell = () => open("fixtures/project-phone-stories.tsx", { platform: "ios", width: 390, height: 844 });
phoneTest("ProjectPageCompactPhone gives the two-line content 8pt vertical padding", async () => {
  const app = await shell();
  const row = app.layout("id:conversation-row:one")!,
    title = app.layout("text:Review example")!,
    facts = app.layout("text:linux-box · main · $0.12 · 2h")!;
  expect(title.y - row.y).toBe(9);
  expect(row.y + row.height - facts.y - facts.height).toBe(9);
});
phoneTest("ProjectPageCompactIconsPhone centers the icon beside the title line", async () => {
  const app = await shell();
  await app.press("role:button[Icons]");
  expect(app.shows("text:linux-box · main · $0.12 · 2h")).toBe(true);
  const title = app.layout("text:Review example")!,
    icon = app.layout("id:conversation-icon:one")!;
  expect(Math.abs(icon.y + icon.height / 2 - title.y - title.height / 2)).toBeLessThan(1);
});
phoneTest("ProjectPageCompactMarksPhone places an element icon, such as an agent's brand mark, in the icon slot", async () => {
  const app = await shell();
  await app.press("role:button[Marks]");
  const title = app.layout("text:Review example")!,
    mark = app.layout("id:brand-mark")!;
  expect(mark.width).toBe(16);
  expect(app.layout("id:conversation-icon:one")).toBeTruthy();
  expect(Math.abs(mark.y + mark.height / 2 - title.y - title.height / 2)).toBeLessThan(1);
});
phoneTest("ProjectPageFactsPhone replaces desktop columns with a joined secondary line", async () => {
  const app = await shell();
  await app.press("role:button[Facts]");
  expect(app.shows("text:linux-box · main · $0.12 · 2h")).toBe(true);
  expect(app.count("text:$0.12")).toBe(0);
  expect(app.shows("text:acme · $1.50 · 1h")).toBe(true);
});
