// Drop integration tests use app-owned file bytes, not filesystem permissions or a real upload.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-drops.tsx", { platform: "macos", width: 680, height: 460 });
test("Drop resolves native file URLs and inserts accepted files in the rich draft", async () => {
  const app = await start();
  await app.dropFiles("id:composer:editor", ["file:///a.png", "file:///b.pdf", "file:///notes.txt"]);
  await app.waitFor("Accepted 2, rejected 1");
  await app.press("label:Send");
  const value = JSON.parse(
    app
      .texts()
      .filter((text) => text.startsWith("["))
      .at(-1)!,
  );
  expect(value.filter((part: any) => part.type === "attachment").map((part: any) => part.name)).toEqual([
    "a.png",
    "b.pdf",
  ]);
  expect(
    value
      .filter((part: any) => typeof part === "string")
      .join("")
      .replaceAll(" ", ""),
  ).toBe("Beforeafter");
});
test("AppTakesEvents suppresses file reading and paste without changing the draft", async () => {
  const app = await start();
  await app.press("App takes events");
  await app.paste("id:composer:editor", { text: "ignored" });
  await app.dropFiles("id:composer:editor", ["file:///a.png"]);
  expect(app.texts().some((text) => text.startsWith("file:///"))).toBe(false);
  expect(app.texts().some((text) => text.startsWith("Accepted"))).toBe(false);
  expect(app.texts()).toContain('["Before after"]');
});
test("Drop failure preserves the draft and exposes the localized file error", async () => {
  const app = await start();
  await app.press("Read fails");
  await app.dropFiles("id:composer:editor", ["file:///a.png"]);
  await app.waitFor("The files could not be opened.");
  expect(app.texts()).toContain('["Before after"]');
});

test("DropAroundText keeps toolbar drops in a row and editor drops inline", async () => {
  const app = await start();
  await app.dropFiles("label:Send", ["file:///a.png"]);
  await app.waitFor("a.png");
  expect(app.shows("id:editable-chip:drop-a.png")).toBe(false);
  await app.dropFiles("id:composer:editor", ["file:///b.pdf"]);
  await app.waitFor("id:editable-chip:drop-b.pdf");
  expect(app.shows("id:editable-chip:drop-a.png")).toBe(false);
  await app.type("id:composer:editor", "!");
  expect(app.texts().find((text) => text.startsWith("["))).toContain('"name":"a.png"');
});
