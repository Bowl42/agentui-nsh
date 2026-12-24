// Native rich completion stays outside the value until Tab, ahead of fenced indentation.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-completion.tsx", { width: 800, height: 600, platform: "macos" });
test("InlineCompletion shows the caller ending without changing the value", async () => {
  const app = await start();
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.type("id:composer:editor", "d");
  await app.waitFor("id:composer:editor:completion");
  expect(app.value("id:composer:editor")).toBe("Write the notes and");
  expect(app.texts()).toContain("\u00a0list the breaking changes first");
});
test("InlineCompletionTab accepts the ending before submission", async () => {
  const app = await start();
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.type("id:composer:editor", "d");
  await app.waitFor("id:composer:editor:completion");
  await app.keyboard.press("tab");
  await app.waitUntil(() => app.value("id:composer:editor") === "Write the notes and list the breaking changes first");
  await app.keyboard.press("enter");
  await app.waitFor('Sent: ["Write the notes and list the breaking changes first"]');
});
test("FenceTabAcceptsCompletion wins over code indentation", async () => {
  const app = await start();
  await app.press("Code draft");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.type("id:composer:editor", "s");
  await app.waitFor("id:composer:editor:completion");
  await app.keyboard.press("tab");
  await app.waitFor('Draft: ["```\\ncodes list the breaking changes first"]');
  await app.press("label:Send");
  await app.waitFor('Sent: ["```\\ncodes list the breaking changes first"]');
});
