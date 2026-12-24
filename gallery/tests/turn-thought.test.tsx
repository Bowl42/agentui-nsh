// Checks the source Thought disclosure, paragraph spacing and icon-column rule using native layout.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("Thought has no redundant work header and opens two aligned paragraphs with a hairline", async () => {
  using app = await open("./fixtures/turn-thought.tsx", { width: 900, height: 700 });
  expect(app.shows("id:closed:work")).toBe(false);
  expect(app.shows("id:opened:work")).toBe(false);
  expect(app.accessibility("id:thought-closed")?.expanded).toBe(false);
  expect(app.accessibility("id:thought-opened")?.expanded).toBe(true);
  expect(app.accessibility("id:thought-opened")?.name?.trim()).toBe("Thought for 12s");
  const first = app.layout("text:The acme config combines the bundles.")!;
  const second = app.layout("text:Sam can split the cache helpers.")!;
  expect(second.y - first.y - first.height).toBe(8);
  const title = app.layout("id:thought-opened >> text:Thought for 12s")!;
  expect(first.x).toBe(title.x);
  const rule = app.layout("id:thought-opened:rule")!;
  expect(rule.width).toBe(1);
  expect(first.x - rule.x).toBe(16);
  if (!(await isHeadless())) {
    await app.setColorScheme("light");
    await app.screenshot("out/turn-thought-light.png");
    await app.setColorScheme("dark");
    await app.screenshot("out/turn-thought-dark.png");
  }
  await app.press("id:thought-closed");
  expect(app.count("text:The acme config combines the bundles.")).toBe(2);
  await app.press("id:thought-opened");
  expect(app.count("text:The acme config combines the bundles.")).toBe(1);
});
