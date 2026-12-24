// Native separators are decorative; orientation is verified through actual geometry.
import { test, open, expect } from "nsh/test";
test("separator horizontal fills its column and vertical rules stretch to row height", async () => {
  const app = await open("fixtures/separator-stories.tsx", { platform: "macos" });
  expect(app.layout("id:rule")!.width).toBe(app.layout("id:horizontal")!.width);
  expect(app.layout("id:rule")!.height).toBe(1);
  for (const id of ["v1", "v2"]) {
    expect(app.layout(`id:${id}`)!.width).toBe(1);
    expect(app.layout(`id:${id}`)!.height).toBe(20);
  }
  expect(JSON.stringify(app.accessibility())).not.toContain('"role":"separator"');
});
test("separator menu rule spans both text lines", async () => {
  const app = await open("fixtures/separator-stories.tsx", { platform: "macos" });
  const rule = app.layout("id:menu-rule")!,
    menu = app.layout("id:menu")!;
  expect(rule.height).toBe(menu.height);
  expect(rule.y).toBe(menu.y);
  expect(rule.width).toBe(1);
});
test("separator list rules keep consistent widths and spacing between entries", async () => {
  const app = await open("fixtures/separator-stories.tsx", { platform: "macos" });
  for (const id of ["list-rule-1", "list-rule-2"]) {
    const rule = app.layout(`id:${id}`)!;
    expect(rule.width).toBe(256);
    expect(rule.height).toBe(1);
    expect(rule.x).toBe(app.layout("id:list")!.x);
  }
  expect(app.layout("text:Runs")!.y - app.layout("id:list-rule-1")!.y).toBe(9);
});
