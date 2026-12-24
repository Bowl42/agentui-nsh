const expect = (actual) => ({
  toBe: (wanted) => {
    if (actual !== wanted) throw new Error(`${actual} != ${wanted}`);
  },
  toEqual: (wanted) => {
    if (JSON.stringify(actual) !== JSON.stringify(wanted)) throw new Error("Unexpected layout");
  },
});
// Native DockArea drags and tab menus exercise reorder, split, move and empty-pane removal.
await app.setViewport(1000, 700);
const state = () => JSON.parse(app.accessibility("id:layout").name);
const first = app.layout("role:tab[Code]"),
  moving = app.layout("role:tab[Changes]");
// drag starts at the center; aim at the leading edge, not the target tab's trailing half.
await app.drag("role:tab[Changes]", { x: first.x + 4 - moving.x - moving.width / 2, y: 0 });
expect(state().tabs.map((tab) => tab.id)).toEqual(["diff", "code", "terminal"]);
const terminal = app.layout("role:tab[Terminal]"),
  area = app.layout("id:browser-dock");
await app.drag("role:tab[Terminal]", {
  x: area.x + area.width - 4 - terminal.x - terminal.width / 2,
  y: area.y + area.height / 2 - terminal.y - terminal.height / 2,
});
expect(state().panes.length).toBe(2);
expect(app.count("role:tablist")).toBe(2);
expect(app.count("role:adjustable[Pane width]")).toBe(1);
await app.press("role:button[Open the preview]");
expect(state().tabs.at(-1).pages[0].title).toBe("Browser");
expect(app.count("role:button[Panel menu]")).toBe(1);
const codeTab = app.layout("role:tab[Code]");
await app.drag("role:tab[Code]", {
  x: area.x + area.width * 0.75 - codeTab.x - codeTab.width / 2,
  y: area.y + area.height / 2 - codeTab.y - codeTab.height / 2,
});
expect(state().tabs.at(-1).id).toBe("code");
await app.rightClick("role:tab[Code]");
await app.press("role:menuitem[Move to pane 1]");
await app.rightClick("role:tab[Code]");
await app.press("role:menuitem[Move to pane 2]");
expect(state().tabs.at(-1).id).toBe("code");
await app.rightClick("role:tab[Terminal]");
await app.press("role:menuitem[Move to a new pane]");
expect(state().panes.length).toBe(3);
await app.rightClick("role:tab[Terminal]");
expect(app.accessibility("role:menuitem[Move to a new pane]").disabled).toBe(true);
await app.keyboard.press("escape");
await app.press("role:button[Close Terminal]");
expect(state().panes.length).toBe(2);
await app.press("role:button[Close Changes]");
expect(app.count("role:tablist")).toBe(1);
