// Composer States context and Add menu are caller-owned slots, with native popup behavior.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-context-menu.tsx", { platform: "macos", width: 800, height: 600 });
test("NewChat shows project and quiet context glyphs above the editor", async () => {
  const app = await start();
  expect(app.shows("label:Project: acme")).toBe(true);
  expect(app.layout("label:Runs on Local")!.y < app.layout("id:composer:editor")!.y).toBe(true);
  expect(app.layout("id:context:icon")!.width).toBe(14);
  expect(app.layout("id:context:chevron")!.width).toBe(12);
});
test("AddMenu uses a 256pt surface with separated file and workspace actions", async () => {
  const app = await start();
  await app.press("role:button[Add]");
  await app.waitFor("role:menuitem[Upload files]");
  expect(app.layout("role:menu")!.width).toBe(256);
  const before = app.layout("role:menuitem[Take a screenshot]")!,
    after = app.layout("role:menuitem[From the workspace]")!;
  expect(after.y - before.y - before.height).toBe(9);
  await app.press("role:menuitem[Upload files]");
  await app.waitFor("Picked: files");
});
