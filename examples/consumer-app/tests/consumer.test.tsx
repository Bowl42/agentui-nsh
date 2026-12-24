import { expect, open, test } from "nsh/test";

test("consumer app renders Rust agentui components and handles interaction", async () => {
  using app = await open("../App.tsx", { platform: "macos", width: 720, height: 600 });
  expect(app.texts()).toContain("Acme Workspace");
  expect(app.texts()).toContain("Clicks: 0");

  await app.press("id:increment");
  expect(app.texts()).toContain("Clicks: 1");

  await app.type("id:consumer-composer:editor", "Ship acme v1");
  await app.press("id:consumer-composer:submit");
  await app.waitFor("text:Ship acme v1");
});
