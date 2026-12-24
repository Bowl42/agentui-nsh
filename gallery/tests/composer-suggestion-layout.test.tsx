// Composer States Mention and Commands use native option dimensions and inline metadata.
import { open, test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("Mention uses 32pt desktop rows and 44pt touch targets", async () => {
  const app = await open("./fixtures/composer-suggestion-states.tsx", { platform: "macos", width: 640, height: 480 });
  await app.type("id:composer:editor", "Compare @app");
  await app.waitFor("role:option[app.ts]");
  expect(app.layout("role:option[app.ts]")!.height).toBe(32);
  const phone = await openPhone("./fixtures/composer-suggestion-states.tsx", { width: 390, height: 844 });
  if (!phone) return;
  await phone.type("id:composer:editor", "Compare @app");
  await phone.waitFor("role:option[app.ts]");
  expect(phone.layout("role:option[app.ts]")!.height).toBe(44);
});
test("Commands keeps trailing metadata on a 20pt text line", async () => {
  const app = await open("./fixtures/composer-suggestion-states.tsx", { platform: "macos", width: 640, height: 480 });
  await app.type("id:composer:editor", "/");
  await app.waitFor("role:listbox[Commands]");
  expect(app.layout("text:38%")!.height).toBe(20);
  await app.press("role:option[compact]");
  await app.waitFor("Executed: compact; Stops: 0");
});
