// Desktop popup placement and boundary navigation must keep long options visible.
import { test, open, expect } from "nsh/test";
for (const size of [12, 14, 16, 18])
  test(`short desktop select keeps selection and boundaries visible at reader size ${size}`, async () => {
    const app = await open("fixtures/select-short-window.tsx", { platform: "macos", width: 821, height: 400 });
    await app.press(`role:button[Reader ${size}]`);
    await app.wait(30);
    await app.press("role:combobox[Memory]");
    expect(app.spanStyle("role:listbox >> text:Archive folder: /unbroken/" + "example".repeat(20))!.fontSize).toBe(
      (14 * size) / 16,
    );
    const list = app.layout("role:listbox")!,
      chosen = app.layout("role:option[Archive folder: /unbroken/" + "example".repeat(20) + "]")!;
    expect(list.y).toBeGreaterThanOrEqual(0);
    expect(list.y + list.height).toBeLessThanOrEqual(400);
    expect(chosen.y + chosen.height).toBeGreaterThan(list.y);
    expect(chosen.y).toBeLessThan(list.y + list.height);
    await app.keyboard.press("end");
    const last = app.layout("role:option[Last project]")!;
    expect(last.y + last.height).toBeLessThanOrEqual(list.y + list.height + 1);
    await app.keyboard.press("home");
    const first = app.layout("role:option[First project]")!;
    expect(first.y).toBeGreaterThanOrEqual(list.y - 1);
    await app.keyboard.press("enter");
    expect(app.texts()).toContain("First project");
    expect(app.count("role:listbox")).toBe(0);
  });
