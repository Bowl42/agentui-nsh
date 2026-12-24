// Rich editing contracts from source DeleteMention and SlowPageTyping.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-rich-editing.tsx", { platform: "macos", width: 640, height: 480 });
test("DeleteMention selects an atom, removes it whole and restores it with Undo", async () => {
  const app = await start();
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.keyboard.press("backspace");
  expect(app.texts().some((text) => text.includes('"type":"mention"'))).toBe(true);
  await app.keyboard.press("backspace");
  await app.waitFor('text:["See "]');
  await app.keyboard.press("mod+z");
  await app.keyboard.press("enter");
  await app.waitFor('text:["See ",{"type":"mention","id":"file:1","label":"app.ts","trigger":"@"}]');
});
test("SlowPageTyping keeps every key while caller values arrive late", async () => {
  const app = await start();
  await app.press("Slow caller");
  await app.type("id:composer:editor", "Add a health check to the deploy");
  await app.waitFor('text:["Add a health check to the deploy"]');
  await app.keyboard.press("enter");
  await app.waitFor('text:sent:["Add a health check to the deploy"]');
  await app.waitFor("text:[]");
});
test("Cloned delayed callback does not overwrite newer typing", async () => {
  const app = await start();
  await app.press("Hold cloned first");
  await app.type("id:composer:editor", "a");
  await app.type("id:composer:editor", "b");
  await app.waitFor('text:["ab"]');
  await app.press("Flush held");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("enter");
  await app.waitFor('text:sent:["ab"]');
});
test("Transformed delayed callback does not overwrite newer typing", async () => {
  const app = await start();
  await app.press("Clear");
  await app.waitFor("text:[]");
  await app.type("id:composer:editor", "a");
  await app.waitFor('text:["a"]');
  await app.press("Hold trimmed next");
  await app.type("id:composer:editor", " ");
  await app.type("id:composer:editor", "b");
  await app.waitFor('text:["a b"]');
  await app.press("Flush held");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("enter");
  await app.waitFor('text:sent:["a b"]');
});
test("Restoring a saved earlier value array is not suppressed as stale", async () => {
  const app = await start();
  await app.press("Clear");
  await app.waitFor("text:[]");
  await app.type("id:composer:editor", "first");
  await app.waitFor('text:["first"]');
  await app.type("id:composer:editor", " second");
  await app.waitFor('text:["first second"]');
  // Delivering the saved array with its old revision is rejected as stale.
  await app.press("Deliver saved stale");
  await app.waitFor('text:["first"]');
  await app.type("id:composer:editor", "");
  await app.keyboard.press("enter");
  await app.waitFor('text:sent:["first second"]');
  // Restoring the same saved array with a fresh intent revision updates the editor.
  await app.press("Restore saved");
  await app.type("id:composer:editor", "!");
  await app.waitFor('text:["first!"]');
  await app.keyboard.press("enter");
  await app.waitFor('text:sent:["first!"]');
});
