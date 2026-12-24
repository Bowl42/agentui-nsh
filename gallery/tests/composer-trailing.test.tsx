// Source SessionTools layout: the context meter takes the free space and ends by Send.
import { open, test, expect } from "nsh/test";
test("Trailing controls end by Send and mode pickers can drop their chevron", async () => {
  const app = await open("./fixtures/composer-trailing.tsx", { platform: "macos", width: 760, height: 400 });
  await app.waitFor("id:composer:trailing");
  const trailing = app.layout("id:composer:trailing")!;
  const send = app.layout("id:composer:submit")!;
  const mode = app.layout("id:mode")!;
  const model = app.layout("id:model")!;
  expect(trailing.x > mode.x + mode.width + 100).toBe(true);
  expect(send.x - (trailing.x + trailing.width) <= 12).toBe(true);
  expect(send.x - (trailing.x + trailing.width) >= 0).toBe(true);
  // Same icon and words; only the chevron differs.
  const withChevron = app.layout("id:mode-chevron")!;
  expect(withChevron.width - mode.width >= 12).toBe(true);
  expect(model.width > 0).toBe(true);
  await app.press("id:mode");
  await app.waitFor("role:option[Auto]");
  await app.press("role:option[Auto]");
  await app.waitFor("label:Permissions: Auto");
});
