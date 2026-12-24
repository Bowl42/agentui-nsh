// Source Popover WithForm/InDialog and DropdownMenu InDialog interactions.
import { test, open, expect } from "nsh/test";
test("popover form focuses the first field and Tab reaches the second", async () => {
  const app = await open("./fixtures/nested-overlays.tsx", { platform: "macos", width: 800, height: 640 });
  await app.press("id:form");
  await app.wait(200);
  expect(app.viewStyle("id:steps")?.opacity).toBe(0.75);
  await app.keyboard.press("mod+a");
  await app.type("label:Max steps", "50");
  expect(app.value("label:Max steps")).toBe("50");
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:tokens")?.opacity).toBe(0.75);
});
for (const kind of ["popover", "menu"]) {
  test(`${kind} Escape inside a dialog closes only the inner overlay`, async () => {
    const app = await open("./fixtures/nested-overlays.tsx", { platform: "macos", width: 800, height: 640 });
    await app.press("id:dialog");
    await app.wait(400);
    await app.press(`id:${kind}`);
    await app.wait(200);
    const child = kind === "popover" ? "id:details" : "role:menuitem[Copy]";
    expect(app.count(child)).toBe(1);
    await app.keyboard.press("escape");
    await app.wait(200);
    expect(app.count(child)).toBe(0);
    expect(app.count("role:dialog[Tool settings]")).toBe(1);
  });
}
