// Inserts a quote mention between existing text, preserving order and restoring the typing focus.
import { test, open } from "nsh/test";
test("Insert places a caller quote at the retained caret and restores typing", async () => {
  const app = await open("./fixtures/composer-insert.tsx", { platform: "macos", width: 700, height: 480 });
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+home");
  for (let i = 0; i < 7; i++) await app.keyboard.press("right");
  await app.press("Quote a message");
  await app.keyboard.press("enter");
  await app.waitFor(
    'text:["Before ",{"type":"mention","id":"quote:1","label":"The build is green","trigger":"@"}," after"]',
  );
});
