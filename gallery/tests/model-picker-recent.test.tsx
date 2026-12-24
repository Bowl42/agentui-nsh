// Source Default, GroupCalledRecent and OneGroupLimit through native tabs and Command.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/model-picker-recent.tsx", { platform: "macos", width: 700, height: 640 });
test("Default puts Recent first and only reveals the highlighted row details", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.waitFor("role:tab[Recent]");
  expect(app.count("role:tab")).toBe(4);
  expect(app.accessibility("role:tab[Acme]")?.selected).toBe(true);
  expect(app.layout("role:tab[Recent]")!.y < app.layout("role:tab[Acme]")!.y).toBe(true);
  expect(app.count("role:option")).toBe(3);
  expect(app.accessibility("role:option[Large · 128k · $1]")?.checked).toBe("true");
  expect(app.viewStyle("id:model-detail:small")?.opacity).toBe(0);
  await app.keyboard.press("down");
  await app.waitUntil(() => app.viewStyle("id:model-detail:small")?.opacity === 1);
  expect(app.shows("Manage models")).toBe(true);
  await app.press("Manage models");
  await app.waitFor("Managed: 1");
});
test("GroupCalledRecent keeps the caller group separate from recent choices", async () => {
  const app = await start();
  await app.press("id:picker");
  await app.press("role:tab[Recently added]");
  expect(app.accessibility("role:tab[Recent]")?.selected).toBe(false);
  expect(app.count("role:option")).toBe(1);
  await app.press("role:tab[Recent]");
  await app.waitFor("role:option[Small · 64k · $0.5]");
  await app.press("role:tab[Recently added]");
  await app.press("role:option[New]");
  await app.waitFor("Chosen: new");
});
test("OneGroupLimit keeps recent separately and searches beyond the initial six models", async () => {
  const app = await start();
  await app.press("One long group");
  await app.press("id:picker");
  await app.waitFor("4 more · type to search");
  expect(app.count("role:option")).toBe(7);
  expect(app.count("role:option[Model 0]")).toBe(2);
  await app.keyboard.press("down");
  expect(
    app.viewStyle("role:option[Model 0] >> nth=0")?.backgroundColor ===
      app.viewStyle("role:option[Model 0] >> nth=1")?.backgroundColor,
  ).toBe(false);
  await app.type("label:Search models", "Model 9");
  expect(app.count("role:option")).toBe(1);
  await app.keyboard.press("enter");
  await app.waitFor("Chosen: model-9");
});

test("PaneHeight fits every short group without retaining an oversized pane", async () => {
  const app = await start();
  await app.press("id:picker");
  for (const group of ["Other", "Recently added", "Recent", "Acme"]) {
    await app.press(`role:tab[${group}]`);
    const pane = app.layout("id:model-picker:pane")!;
    const rail = app.layout("role:tablist[Model groups]")!;
    const last = app.layout(`role:option >> nth=${app.count("role:option") - 1}`)!;
    expect(last.y + last.height <= pane.y + pane.height).toBe(true);
    expect(pane.height <= Math.max(rail.height, last.y + last.height - pane.y) + 8).toBe(true);
    expect(pane.height < 320).toBe(true);
  }
});
