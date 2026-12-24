// agentui's suggestion list: an opened item's list is the app's current one, rows carry icon, line and group, and its footer names the keys.
import { open, test, expect } from "nsh/test";
test("an opened group shows children that arrive after it opened", async () => {
  using app = await open("./fixtures/composer-suggestion-async.tsx", { width: 800, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "@");
  await app.waitFor("role:option[Files]");
  await app.press("role:option[Files]");
  await app.waitFor("role:option[app.ts]");
  expect(app.value("id:composer:editor")).toBe("@");
});
test("rows group under headings, keep a description line, and the footer shows key hints", async () => {
  using app = await open("./fixtures/composer-suggestion-async.tsx", { width: 800, height: 640, platform: "macos" });
  await app.type("id:composer:editor", "@");
  await app.waitFor("role:option[Files]");
  expect(app.shows("text:Start")).toBe(true);
  expect(app.texts().filter((t) => t === "Browse").length).toBe(1);
  expect(app.shows("text:With another agent")).toBe(true);
  expect(app.layout("role:option[Files]")!.height).toBe(32);
  expect(app.layout("role:option[New conversation]")!.height).toBeGreaterThan(32);
  for (const t of ["move", "insert", "close"]) expect(app.shows(`text:${t}`)).toBe(true);
  await app.press("role:option[Files]");
  await app.waitFor("text:back");
  expect(app.shows("text:close")).toBe(false);
});
