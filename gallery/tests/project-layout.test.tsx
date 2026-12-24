// Native equivalents of project story plays: geometry, independent activation and owned scrolling.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
async function story(name: string) {
  const app = await open("fixtures/project-layout.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.press(`role:button[${name}]`);
  return app;
}
test("Project EmptyProject keeps one creation control with caller content", async () => {
  const app = await story("Empty");
  expect(app.count("text:No conversations yet")).toBe(1);
  expect(app.count("text:Conversations started in this project show here.")).toBe(0);
  expect(app.count("role:button[New conversation]")).toBe(1);
  expect(app.count("role:header[Earlier work]")).toBe(1);
  await app.press("role:button[New conversation]");
  expect(app.texts()).toContain("Started app");
});
test("Project SubPage links back above the heading", async () => {
  const app = await story("Back");
  const back = app.layout("role:link[Settings]")!;
  const title = app.layout("role:header[Security]")!;
  expect(back.y + back.height).toBeLessThanOrEqual(title.y);
  expect(Math.abs(back.x - title.x)).toBeLessThanOrEqual(4);
  await app.press("role:link[Settings]");
  expect(app.texts()).toContain("Back selected");
});
test("Project SubPageUntitled keeps one heading close to its back link", async () => {
  const app = await story("Untitled");
  expect(app.count("role:header")).toBe(1);
  const back = app.layout("role:link[Settings]")!;
  const title = app.layout("role:header[sam]")!;
  expect(title.y - back.y - back.height).toBeGreaterThanOrEqual(0);
  expect(title.y - back.y - back.height).toBeLessThanOrEqual(8);
  expect(title.width).toBeLessThanOrEqual(752);
  await app.type("label:Role", "Editor");
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Back selected");
});
test("Project PageFooter stays at the foot inside the page column", async () => {
  const app = await story("Footer");
  const body = app.layout("id:layout-body")!;
  const footer = app.layout("id:page-footer-content")!;
  expect(footer.width).toBe(752);
  expect(Math.abs(footer.x - (body.x + body.width / 2 - 376))).toBeLessThan(1);
  // On the Rust page: agentui's footer is `sticky bottom-0` in the page's
  // scroll (agentui/src/components/agent-app/agent-app-project.tsx, af666c4). nsh pins sticky
  // views on the platform's scroll; the headless engine lays them out unpinned (as the dialog's
  // footer, tests/dialog.test.tsx).
  if (await isHeadless()) {
    expect(footer.y).toBeGreaterThan(app.layout("text:Snippet 50")!.y);
    expect(body.y + body.height).toBeLessThanOrEqual(footer.y);
  } else {
    expect(footer.y + footer.height).toBeLessThanOrEqual(body.y + body.height + 1);
    expect(footer.y).toBeGreaterThanOrEqual(body.y + body.height - footer.height - 20);
  }
});
test("Project PageFill gives the list its own scrolling below the heading", async () => {
  const app = await story("Fill");
  const list = app.layout("id:snippet-list")!;
  const title = app.layout("role:header[Snippets]")!;
  const footer = app.layout("id:page-footer-content")!;
  expect(list.y).toBeGreaterThan(title.y + title.height);
  expect(list.y + list.height).toBeLessThanOrEqual(footer.y);
  await app.scroll("id:snippet-list", 1000);
  expect(app.layout("role:header[Snippets]")!.y).toBe(title.y);
  expect(app.layout("id:page-footer-content")!.y).toBe(footer.y);
  await app.press("role:button[Last snippet]");
  expect(app.count("text:Snippet 2000")).toBe(1);
});
for (const name of ["Compact", "Icons", "Facts"]) {
  test(`Project ${name} shares trailing metadata columns`, async () => {
    const app = await story(name);
    const first = app.layout("role:link[Review example]")!;
    const second = app.layout("role:link[Check example]")!;
    if (name !== "Facts") {
      expect(first.height).toBe(32);
      expect(second.y - first.y - first.height).toBe(0);
    }
    const menus = ["Review example", "Check example", "Read example"].map((title) =>
      app.layout(`role:button[More for ${title}]`)!,
    );
    for (const menu of menus) expect(menu.x + menu.width).toBe(menus[0].x + menus[0].width);
    const finalColumn = app.layout("id:conversation-meta:one:3")!;
    expect(menus[0].x).toBeGreaterThan(finalColumn.x + finalColumn.width);
    if (name === "Icons") {
      const icon = app.layout("id:conversation-icon:one")!;
      const title = app.layout("text:Review example")!;
      expect(Math.abs(icon.y + icon.height / 2 - title.y - title.height / 2)).toBeLessThan(1);
    }
    for (const [column, a, b] of [
      [0, "linux-box", "acme"],
      [1, "main", "feature"],
      [2, "$0.12", "$1.50"],
      [3, "2h", "1h"],
    ]) {
      const one = app.layout(`text:${a} >> nth=0`)!;
      const two = app.layout(`text:${b}`)!;
      expect(Math.abs(Number(column) < 2 ? one.x - two.x : one.x + one.width - two.x - two.width)).toBeLessThan(1);
      const boxes = ["one", "two", "three"].map((id) => app.layout(`id:conversation-meta:${id}:${column}`)!);
      for (const box of boxes) {
        expect(box.x).toBe(boxes[0].x);
        expect(box.width).toBe(boxes[0].width);
      }
    }
  });
}
test("Project ProjectRowActions routes separately from pin and menu", async () => {
  const app = await story("Actions");
  expect(app.count("text:What the agent reads first in this project.")).toBe(1);
  await app.press("role:link[Review example]");
  expect(app.texts()).toContain("#/c/one");
  await app.press("role:button[Pin one]");
  expect(app.texts()).toContain("Pinned one");
  await app.press("role:button[More for Review example]");
  expect(app.count("role:menuitem[Rename]")).toBe(1);
  await app.keyboard.press("escape");
  expect(app.count("role:menuitem[Rename]")).toBe(0);
  expect(app.texts()).toContain("Pinned one");
});
test("Project NoPath uses its explicit name", async () => {
  const app = await story("No path");
  expect(app.count("role:header[acme]")).toBe(1);
});
test("Project PageDescriptionWraps reads the whole narrow description", async () => {
  const app = await story("Wrap");
  const box = app.layout(
    "text:Snippets saved from a conversation, to paste into another one, kept with the project in ~/code/app/.snippets/saved",
  )!;
  expect(box.width).toBeLessThanOrEqual(288);
  expect(box.height).toBeGreaterThan(40);
});

test("Project SettingsPage aligns responsive fields on the twelve-column page grid", async () => {
  const app = await story("Settings");
  const title = app.layout("role:header[Settings]")!;
  const input = app.layout("id:settings:Device name")!;
  expect(title.width).toBe(752);
  expect(input.x - title.x).toBe(256);
  expect(input.width).toBe(496);
  expect(app.accessibility("id:settings:Device name")?.name).toBe("Device name");
  await app.type("id:settings:Device name", "-example");
  expect(app.value("id:settings:Device name")).toBe("linux-box-example");
});
