// Source Drawer Position and Scrollable plays; native base owns swipe and focus.
import { test, open, expect } from "nsh/test";
test("drawer opens at all four edges and Escape dismisses each", async () => {
  const app = await open("./fixtures/drawer-stories.tsx", { platform: "macos", width: 800, height: 640 });
  for (const side of ["top", "bottom", "left", "right"]) {
    await app.press(`id:open:${side}`);
    await app.wait(500);
    expect(app.count("role:dialog[Run notes]")).toBe(1);
    const notes = app.layout("id:notes")!;
    if (side === "top") expect(notes.y < 80).toBe(true);
    if (side === "bottom") expect(notes.y > 250).toBe(true);
    if (side === "left") expect(notes.x < 40).toBe(true);
    if (side === "right") expect(notes.x > 400).toBe(true);
    await app.keyboard.press("escape");
    await app.wait(500);
    expect(app.count("role:dialog[Run notes]")).toBe(0);
  }
});
test("drawer notes scroll without moving its footer or dismissing", async () => {
  const app = await open("./fixtures/drawer-stories.tsx", { platform: "macos", width: 800, height: 640 });
  await app.press("id:open:bottom");
  await app.wait(500);
  const before = app.layout("text:Note 1: Changes are saved automatically.")!,
    footer = app.layout("id:done")!;
  await app.scroll("id:notes", 200);
  expect(app.layout("text:Note 1: Changes are saved automatically.")!.y < before.y).toBe(true);
  expect(app.layout("id:done")!.y).toBe(footer.y);
  expect(app.count("role:dialog[Run notes]")).toBe(1);
  await app.press("id:done");
  await app.wait(500);
  expect(app.count("role:dialog[Run notes]")).toBe(0);
});
