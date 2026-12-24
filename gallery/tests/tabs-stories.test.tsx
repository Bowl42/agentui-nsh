// Source Tabs plays: End/wraparound, vertical arrows, named icons and adjacent controls.
import { test, open, expect } from "nsh/test";
test("tabs End and wraparound update the selected panel", async () => {
  const app = await open("fixtures/tabs-stories.tsx", { platform: "macos" });
  expect(app.accessibility("id:Chat")?.selected).toBe(true);
  expect(app.texts()).toContain("Chat panel");
  for (let n = 0; n < 10 && app.viewStyle("id:Chat")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:Chat")?.opacity).toBe(0.75);
  await app.keyboard.press("right");
  expect(app.viewStyle("id:Runs")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.accessibility("id:Runs")?.selected).toBe(true);
  expect(app.texts()).toContain("Runs panel");
  expect(app.texts()).not.toContain("Chat panel");
  await app.keyboard.press("end");
  expect(app.viewStyle("id:Tools")?.opacity).toBe(0.75);
  await app.keyboard.press("right");
  expect(app.viewStyle("id:Chat")?.opacity).toBe(0.75);
  await app.keyboard.press("space");
  expect(app.accessibility("id:Chat")?.selected).toBe(true);
});
test("dropdown beside tabs restores trigger focus without selecting a tab", async () => {
  const app = await open("fixtures/tabs-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 10 && app.viewStyle("id:more")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:more")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.shows("role:menuitem[Export]")).toBe(true);
  await app.keyboard.press("escape");
  await app.wait(300);
  expect(app.viewStyle("id:more")?.opacity).toBe(0.75);
  expect(app.accessibility("id:Chat")?.selected).toBe(true);
});
test("vertical tabs use Down to focus and select the next panel", async () => {
  const app = await open("fixtures/tabs-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 12 && app.viewStyle("id:vertical-Chat")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:vertical-Chat")?.opacity).toBe(0.75);
  await app.keyboard.press("down");
  expect(app.viewStyle("id:vertical-Runs")?.opacity).toBe(0.75);
  expect(app.accessibility("id:vertical-Runs")?.selected).toBe(true);
  expect(app.texts()).toContain("Vertical Runs panel");
  expect(app.layout("id:vertical-Runs")!.y).toBeGreaterThan(app.layout("id:vertical-Chat")!.y);
});
test("icon only tabs select Search by accessible name", async () => {
  const app = await open("fixtures/tabs-stories.tsx", { platform: "macos" });
  await app.press("role:tab[Search]");
  expect(app.accessibility("id:icon-search")?.selected).toBe(true);
  expect(app.accessibility("id:icon-chat")?.selected).toBe(false);
});
test("input and button beside tabs remain separate keyboard stops", async () => {
  const app = await open("fixtures/tabs-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 12 && app.viewStyle("id:search-chat")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:search-chat")?.opacity).toBe(0.75);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:search")?.opacity).toBe(0.75);
  await app.type("id:search", "acme");
  expect(app.value("id:search")).toBe("acme");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Created: 1");
  expect(app.accessibility("id:search-chat")?.selected).toBe(true);
});
