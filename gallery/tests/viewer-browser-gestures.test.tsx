// Browser gestures across the pane, Files and caller-hosted tab strip fixtures.
import { test, open, expect, type App } from "nsh/test";
import { isHeadless } from "./target";

// nsh-testing 0.8.1 src/agent.rs:1375-1403: macOS cannot hold a drag or modifier.
async function supportsHolds() {
  if (await isHeadless()) return true;
  using app = await open("./fixtures/gesture-platform.tsx");
  const os = app.accessibility("id:os")!.name;
  return os === "linux" || os === "windows";
}
const holdTest = (await supportsHolds()) ? test : test.skip;

const notes = "role:tab[Notes]";
const changes = "role:tab[Changes]";
const web = "role:tab[Browser]";
function dock(app: App) {
  const state = () => JSON.parse(app.accessibility("id:layout")!.name);
  const move = (selector: string, x: number, dy = 0) => {
    const tab = app.layout(selector)!;
    return { x: x - tab.x - tab.width / 2, y: dy };
  };
  const before = (selector: string) => app.layout(selector)!.x + 2;
  return { state, move, before };
}

holdTest("Browser previews insertion and edge splits before committing on release", async () => {
  using app = await open("./fixtures/browser-dock.tsx", { platform: "macos", width: 1000, height: 700 });
  const { state, move, before } = dock(app);
  await app.dragAndHold(changes, move(changes, before(notes)));
  expect(app.layout("id:browser-drop")!.width).toBe(2);
  expect(state().tabs[0].id).toBe('file:a"b.txt');
  await app.drop();
  expect(app.count("id:browser-drop")).toBe(0);
  expect(state().tabs[0].id).toBe("file:c\\d'].ts");
  expect(state().active).toBe(state().tabs[0].id);

  await app.dragAndHold(notes, move(notes, 990, 120));
  expect(app.layout("id:browser-drop")!.x).toBeGreaterThan(740);
  expect(state().panes.length).toBe(2);
  await app.drop();
  expect(state().panes.length).toBe(3);
  expect(app.layout(notes)!.x > app.layout(web)!.x).toBe(true);
});

test("Browser tab drops reorder, split at an edge and merge through another bar", async () => {
  using app = await open("./fixtures/browser-dock.tsx", { platform: "macos", width: 1000, height: 700 });
  const { state, move, before } = dock(app);
  await app.drag(changes, move(changes, before(notes)));
  expect(app.count("id:browser-drop")).toBe(0);
  expect(state().tabs[0].id).toBe("file:c\\d'].ts");
  expect(state().active).toBe(state().tabs[0].id);
  await app.drag(notes, move(notes, 990, 120));
  expect(state().panes.length).toBe(3);
  expect(app.layout(notes)!.x > app.layout(web)!.x).toBe(true);
  await app.drag(notes, move(notes, before(web)));
  expect(state().panes.length).toBe(2);
  expect(state().tabs[1].pane).toBe("right");
  expect(state().tabs[1].id).toBe('file:a"b.txt');
  await app.drag(changes, move(changes, 750, 120));
  expect(app.count("role:tablist")).toBe(1);
  expect(state().tabs[2].id).toBe("file:c\\d'].ts");
});

test("Browser pane width follows the pointer and keyboard, clamps and survives stacking", async () => {
  using app = await open("./fixtures/browser-dock.tsx", { platform: "macos", width: 1000, height: 700 });
  const handle = "role:adjustable[Pane width]";
  const width = () => Math.floor(app.layout(handle)!.x + app.layout(handle)!.width / 2);
  await app.drag(handle, { x: -80, y: 0 });
  expect(width()).toBe(420);
  await app.press(handle);
  await app.keyboard.press("right");
  expect(width()).toBe(520);
  await app.keyboard.press("home");
  expect(width()).toBe(160);
  await app.drag(handle, { x: 900, y: 0 });
  expect(width()).toBe(840);
  await app.setViewport(360, 700);
  expect(app.count(handle)).toBe(0);
  await app.setViewport(1000, 700);
  expect(width()).toBe(840);
});

test("Browser renderTabBar reorders in its host and splits over its own pages", async () => {
  using app = await open("fixtures/browser-tabbar-slot.tsx", { platform: "macos", width: 1000, height: 800 });
  const one = "role:tab[One]";
  const two = "role:tab[Two]";
  const move = (x: number) => x - app.layout(two)!.x - app.layout(two)!.width / 2;
  await app.drag(two, { x: move(app.layout(one)!.x + 2), y: 0 });
  expect(app.layout(two)!.x < app.layout(one)!.x).toBe(true);
  await app.drag(two, { x: move(990), y: 120 });
  expect(app.count("id:external-bar >> role:tablist")).toBe(0);
  expect(app.count("id:browser-body >> role:tablist")).toBe(2);
  expect(app.layout(two)!.x > app.layout(one)!.x).toBe(true);
  await app.press("role:button[Close Two]");
  expect(app.count("id:external-bar >> role:tablist")).toBe(1);
  expect(app.count("id:browser-body >> role:tablist")).toBe(0);
});

// Middle release and Cmd-click share OpenNewTab. The driver can inject only
// the latter (nsh-testing 0.8.1 src/module.rs:1180-1183, src/agent.rs:1847-1848).
holdTest("Browser Files opens a new adjacent tab through the file row without replacing history", async () => {
  using app = await open("./fixtures/browser-navigate.tsx", { platform: "macos", width: 900, height: 700 });
  await app.keyboard.down("cmd");
  await app.press("id:file-row:package.json");
  await app.keyboard.up("cmd");
  expect(app.count("role:tab")).toBe(3);
  expect(app.accessibility("role:tab[package.json]")!.selected).toBe(true);
  await app.press("role:tab[Files]");
  expect(app.count("role:treeitem[package.json]")).toBe(1);
  expect(app.count("role:button[Forward]")).toBe(0);
});

test("Browser ignores a tab released over a caller action", async () => {
  using app = await open("./fixtures/browser-dock.tsx", { platform: "macos", width: 1000, height: 700 });
  const before = app.accessibility("id:layout")!.name;
  const tab = app.layout("role:tab[Notes]")!;
  const action = app.layout("role:button[Panel menu]")!;
  await app.drag("role:tab[Notes]", { x: action.x + action.width / 2 - tab.x - tab.width / 2, y: 0 });
  expect(app.accessibility("id:layout")!.name).toBe(before);
});

test("Browser titlebar split keeps page height and surviving tab menus follow their destinations", async () => {
  using app = await open("./fixtures/browser-titlebar-appearance.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.rightClick("role:tab[Three]");
  await app.press("role:menuitem[Move to a new pane]");
  expect(app.count("role:tablist")).toBe(2);
  expect(app.layout("id:browser-pane:three")!.height).toBeGreaterThan(600);
  await app.rightClick("role:tab[Two]");
  await app.press("role:menuitem[Move to pane 2]");
  expect(app.layout("role:tab[Two]")!.x > app.layout("role:tab[Three]")!.x).toBe(true);
  await app.keyboard.press("ctrl+shift+pageup");
  expect(app.layout("role:tab[Two]")!.x < app.layout("role:tab[Three]")!.x).toBe(true);
  await app.keyboard.press("ctrl+shift+pageup");
  expect(app.layout("role:tab[Two]")!.x < 500).toBe(true);
  await app.keyboard.press("ctrl+shift+pagedown");
  expect(app.layout("role:tab[Two]")!.x > 500).toBe(true);
});

test("Browser caller-hosted keyboard split moves focus with the tab", async () => {
  using app = await open("./fixtures/browser-tabbar-slot.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.rightClick("role:tab[Two]");
  await app.press("role:menuitem[Move left]");
  expect(app.layout("role:tab[Two]")!.x < app.layout("role:tab[One]")!.x).toBe(true);
  await app.keyboard.press("ctrl+\\");
  expect(app.count("role:tablist")).toBe(2);
  await app.keyboard.press("ctrl+shift+pageup");
  expect(app.count("id:external-bar >> role:tablist")).toBe(1);
});
