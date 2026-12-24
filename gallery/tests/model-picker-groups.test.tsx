// Source provider/group stories with native tabs, search and custom input.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/model-picker-groups.tsx", { platform: "macos", width: 800, height: 700 });
test("Groups limits the pane and selection closes it", async () => {
  const app = await start();
  await app.press("id:groups");
  await app.press("label:Local · Acme");
  expect(app.count("role:option")).toBe(6);
  await app.waitFor("4 more · type to search");
  await app.press("Local 3");
  await app.waitFor("text:model:local-3");
  expect(app.shows("label:Search models")).toBe(false);
});
test("Sections names repeated families by source and searches that source", async () => {
  const app = await start();
  await app.press("id:groups");
  await app.press("label:Local · Acme");
  expect(app.accessibility("id:model-picker:command")?.label).toBe("Local · Acme");
  await app.type("label:Search models", "local");
  expect(app.shows("Local · Acme")).toBe(true);
  // agentui's rail stays while searching and its tab is named "Official · Acme"; the search's
  // heading is what must not show.
  expect(app.shows("text:Official · Acme")).toBe(false);
});
test("GroupHeaders switches provider headers and hides them during search", async () => {
  const app = await start();
  await app.press("id:groups");
  expect(app.shows("Acme plan")).toBe(true);
  expect(app.shows("Local plan")).toBe(false);
  expect(app.layout("text:Acme plan")!.y < app.layout("role:option[Alpha]")!.y).toBe(true);
  await app.press("label:Local · Acme");
  expect(app.shows("Local plan")).toBe(true);
  expect(app.shows("Acme plan")).toBe(false);
  await app.type("label:Search models", "local");
  expect(app.shows("Local plan")).toBe(false);
});
test("GroupHeaderInItsPane contains the full short header and list", async () => {
  const app = await start();
  await app.press("id:groups");
  const pane = app.layout("id:model-picker:pane")!,
    header = app.layout("text:Acme plan")!,
    last = app.layout("text:Latest")!;
  expect(header.y >= pane.y).toBe(true);
  expect(last.y + last.height <= pane.y + pane.height).toBe(true);
  await app.press("label:Local · Acme");
  const next = app.layout("id:model-picker:pane")!,
    local = app.layout("text:Local plan")!,
    end = app.layout("text:Local 5")!;
  expect(local.y >= next.y).toBe(true);
  expect(end.y + end.height <= next.y + next.height).toBe(true);
});
test("SectionIcon precedes the source heading at fourteen points", async () => {
  const app = await start();
  await app.press("id:groups");
  const icon = app.layout("id:section-icon")!,
    name = app.layout("text:Local")!;
  expect(icon.width).toBe(14);
  expect(icon.x + icon.width < name.x).toBe(true);
});
test("ActiveOnOpen chooses the selected models group without committing", async () => {
  const app = await start();
  await app.press("Choose local");
  await app.press("id:groups");
  expect(app.accessibility("role:tab[Local · Acme]")?.selected).toBe(true);
  expect(app.shows("Local 2")).toBe(true);
  await app.keyboard.press("escape");
  expect(app.texts().join(" ").includes("model:")).toBe(false);
});
test("GroupIcon precedes the model and disappears for an unmarked provider", async () => {
  const app = await start();
  expect(app.shows("id:model-picker:group-icon")).toBe(true);
  await app.press("Choose local");
  expect(app.shows("id:model-picker:group-icon")).toBe(false);
});
test("CustomInput is pinned below the list and reports its group", async () => {
  const app = await start();
  await app.press("id:groups");
  await app.press("label:Local · Acme");
  const pane = app.layout("id:model-picker:pane")!,
    foot = app.layout("id:model-picker:pane-foot")!;
  expect(Math.abs(pane.y + pane.height - foot.y - foot.height) <= 1).toBe(true);
  // agentui names the field's button by its words for the typed id: `Use “”` while empty.
  expect(app.enabled("label:Use “”")).toBe(false);
  await app.type("label:Another model's id", "custom-model");
  await app.keyboard.press("enter");
  await app.waitFor("text:custom:custom-model:second:main");
});
test("Pages goes back on Escape and selects from a further provider", async () => {
  const app = await start();
  await app.press("id:groups");
  await app.press("Desktop");
  await app.waitFor("Back");
  expect(app.shows("Manage models")).toBe(false);
  await app.keyboard.press("escape");
  await app.waitFor("Desktop");
  expect(app.shows("Manage models")).toBe(true);
  await app.press("Desktop");
  await app.press("label:Qwen");
  await app.press("Qwen coder");
  await app.waitFor("text:page:desktop|page:main|page:desktop|model:qwen|page:main");
  expect(app.accessibility("id:groups")?.label).toBe("Model: Qwen coder");
});
test("PageChange reports every entry and exit and keeps loading free of empty panes", async () => {
  const app = await start();
  await app.press("Loading page");
  await app.press("id:groups");
  await app.press("Desktop");
  await app.waitFor("Refreshing models…");
  expect(app.shows("No models found")).toBe(false);
  expect(app.shows("id:model-picker:pane")).toBe(false);
  await app.press("Back");
  await app.press("Desktop");
  await app.keyboard.press("escape");
  await app.keyboard.press("escape");
  await app.waitFor("text:page:desktop|page:main|page:desktop|page:main");
});
test("PageCustomInput reports the further page and shown group", async () => {
  const app = await start();
  await app.press("id:groups");
  await app.press("Desktop");
  await app.press("label:Qwen");
  await app.type("label:Another model's id", "qwen-next");
  await app.keyboard.press("enter");
  await app.waitFor("text:page:desktop|page:main|custom:qwen-next:desk-two:desktop");
});

test("ModelSections orders unsectioned models first then contiguous families", async () => {
  const app = await start();
  await app.press("Families");
  await app.press("id:groups");
  const labels = ["Latest", "Alpha", "Alpha old", "Beta"];
  const ys = labels.map((n) => app.layout("role:option[" + n + "]")!.y);
  expect(ys.every((y, i) => i === 0 || y > ys[i - 1]!)).toBe(true);
  expect(app.shows("Large")).toBe(true);
  expect(app.shows("Small")).toBe(true);
  await app.type("label:Search models", "alpha");
  expect(app.count("role:option")).toBe(2);
  expect(app.shows("text:Large")).toBe(false);
  expect(app.shows("Official · Acme")).toBe(true);
});
test("CustomModel offers an unmatched id and keeps app actions available", async () => {
  const app = await start();
  await app.press("id:groups");
  await app.press("Manage models");
  await app.type("label:Search models", "my-local-model");
  // agentui's row says the id in quotes (`labels.custom`): "Use “my-local-model”".
  await app.press("label:Use “my-local-model”");
  await app.waitFor("text:manage|custom:my-local-model:undefined:main");
});

test("GroupHeadersFlat puts each provider summary under its heading", async () => {
  const app = await start();
  await app.press("Flat");
  await app.press("id:groups");
  expect(app.shows("id:model-picker:pane")).toBe(false);
  for (const [heading, header] of [
    ["Official · Acme", "Acme plan"],
    ["Local · Acme", "Local plan"],
  ]) {
    expect(app.shows(header)).toBe(true);
    expect(app.layout("text:" + heading)!.y < app.layout("text:" + header)!.y).toBe(true);
  }
});
test("AppSlots preserves trigger end header and searched group suffix", async () => {
  const app = await start();
  const end = app.layout("id:trigger-end")!,
    name = app.layout("text:Alpha")!;
  expect(end.x > name.x).toBe(true);
  await app.press("id:groups");
  expect(app.layout("text:Usage header")!.y < app.layout("label:Search models")!.y).toBe(true);
  expect(app.shows("id:usage-end")).toBe(true);
  await app.type("label:Search models", "alpha");
  expect(app.shows("id:usage-end")).toBe(true);
});

test("GroupKeys moves across sections returns to search and resumes typing", async () => {
  const app = await start();
  await app.press("id:groups");
  await app.keyboard.press("left");
  expect(app.accessibility("role:tab[Official · Acme]")?.selected).toBe(true);
  await app.keyboard.press("down");
  expect(app.accessibility("role:tab[Local · Acme]")?.selected).toBe(true);
  expect(app.shows("Local 0")).toBe(true);
  await app.keyboard.press("right");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("text:model:local-1");
  await app.press("id:groups");
  await app.keyboard.press("left");
  for (const key of "beta") await app.keyboard.press(key);
  expect(app.value("label:Search models")).toBe("beta");
  expect(app.shows("role:option[Beta]")).toBe(true);
});
