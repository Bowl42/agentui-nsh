// Skeleton geometry checks cover source shape stories; reduced motion makes captures stable.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/skeleton-stories.tsx";
test("default skeleton preserves a 192 by 16 placeholder", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  expect(app.layout("id:default")?.width).toBe(192);
  expect(app.layout("id:default")?.height).toBe(16);
  expect(app.viewStyle("id:default")?.backgroundColor).toBeTruthy();
  expect(app.viewStyle("id:default")?.opacity).toBe(1);
});
test("avatar skeleton keeps a forty point circle beside two lines", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  const avatar = app.layout("id:avatar")!,
    name = app.layout("id:avatar-name")!,
    detail = app.layout("id:avatar-detail")!;
  expect(avatar.width).toBe(40);
  expect(avatar.height).toBe(40);
  expect(name.x - avatar.x - avatar.width).toBe(16);
  expect(detail.x).toBe(name.x);
  expect(detail.y - name.y - name.height).toBe(8);
});
test("card skeleton has inset fractional headings and square media", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  const title = app.layout("id:card-title")!,
    subtitle = app.layout("id:card-subtitle")!,
    square = app.layout("id:card-square")!;
  expect(square.width).toBe(square.height);
  expect(title.x).toBe(square.x);
  expect(subtitle.x).toBe(square.x);
  expect(Math.round(title.width)).toBe(Math.round((square.width * 2) / 3));
  expect(Math.round(subtitle.width)).toBe(Math.round(square.width / 2));
});
test("text skeleton keeps two full lines and a shorter final line", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  const first = app.layout("id:line-1")!,
    second = app.layout("id:line-2")!,
    third = app.layout("id:line-3")!;
  expect(first.height).toBe(16);
  expect(second.width).toBe(first.width);
  expect(third.width).toBe(first.width * 0.75);
  expect(second.y - first.y - first.height).toBe(8);
  expect(third.y - second.y - second.height).toBe(8);
});
test("form skeleton separates labels controls and submit placeholder", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  for (const id of [1, 2]) {
    const label = app.layout(`id:label-${id}`)!,
      control = app.layout(`id:control-${id}`)!;
    expect(control.height).toBe(40);
    expect(control.y - label.y - label.height).toBe(12);
  }
  const first = app.layout("id:control-1")!,
    next = app.layout("id:label-2")!,
    submit = app.layout("id:submit")!;
  expect(next.y - first.y - first.height).toBe(28);
  expect(submit.height).toBe(36);
});
test("table skeleton aligns three columns and keeps placeholders silent", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  for (const col of [0, 1, 2]) {
    const first = app.layout(`id:cell-0-${col}`)!;
    for (const row of [1, 2]) {
      expect(app.layout(`id:cell-${row}-${col}`)?.x).toBe(first.x);
      expect(app.layout(`id:cell-${row}-${col}`)?.width).toBe(first.width);
    }
  }
  expect(app.accessibility("role:group[Loading runs]")?.children).toEqual([]);
});
