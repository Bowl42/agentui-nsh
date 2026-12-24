// NarrowPanes: native keyed panels retain input state while changing groups and width.
import { test, open, expect } from "nsh/test";
test("Browser NarrowPanes: native compact switching retains page state across width changes", async () => {
  using app = await open("./fixtures/browser-dock.tsx", { platform: "macos", width: 360, height: 700 });
  expect(app.count("role:tablist")).toBe(1);
  expect(app.layout("id:note")!.width).toBeGreaterThan(300);
  await app.type("id:note", "kept");
  await app.press("role:button[Pane 1/2]");
  expect(app.accessibility("role:menuitemradio[1 Notes]")!.checked).toBe("true");
  await app.press("role:menuitemradio[2 Browser]");
  expect(app.count("role:tab[Notes]")).toBe(0);
  await app.setViewport(640, 700);
  expect(app.count("role:tablist")).toBe(2);
  await app.setViewport(360, 700);
  await app.press("role:button[Pane 2/2]");
  await app.keyboard.press("escape");
  await app.keyboard.press("enter");
  await app.press("role:menuitemradio[1 Notes]");
  expect(app.value("id:note")).toBe("kept");
});

test("Browser PathIds: native dock reorder and split retain opaque panel identifiers", async () => {
  using app = await open("./fixtures/browser-dock.tsx", { platform: "macos", width: 1000, height: 700 });
  await app.press("role:tab[Notes]");
  await app.keyboard.press("tab");
  await app.keyboard.press("ctrl+shift+pagedown");
  let state = JSON.parse(app.accessibility("id:layout")!.name);
  expect(state.tabs.slice(0, 2).map((tab: { id: string }) => tab.id)).toEqual(["file:c\\d'].ts", 'file:a"b.txt']);
  await app.keyboard.press("ctrl+\\");
  state = JSON.parse(app.accessibility("id:layout")!.name);
  expect(state.panes.length).toBe(3);
  expect(state.active).toBe('file:a"b.txt');
  expect(app.count("role:tablist")).toBe(3);
});
