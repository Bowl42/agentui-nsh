// Native atom JSON, plain serialization and keyboard selection retain restored order.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-atoms.tsx", { platform: "macos", width: 720, height: 500 });
test("Restore preserves duplicate mentions files and links in the ordered draft", async () => {
  const app = await start();
  await app.waitUntil(() => app.layout("id:composer:editor")!.height >= 64);
  expect(app.texts()).toContain(
    "Compare @app.ts with @app.ts\nfrom #Release notes and spec.pdf per https://example.com/guide",
  );
  expect(app.texts()).toContain("Compare [file] with [file]\nfrom [session] and [pdf] per https://example.com/guide");
  await app.type("id:composer:editor", "");
  await app.press("label:Send");
  expect(JSON.parse(app.texts().find((text) => text.startsWith("["))!).at(-1)).toEqual({
    type: "link",
    url: "https://example.com/guide",
    title: "Build guide",
  });
});
test("file selection opens without sending and arrows navigate around it", async () => {
  const app = await start();
  await app.press("File draft");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  for (let i = 0; i < 6; i++) await app.keyboard.press("left");
  await app.keyboard.press("backspace");
  await app.waitFor("role:button[Remove]");
  expect(app.shows("spec.pdf, selected")).toBe(true);
  await app.keyboard.press("enter");
  await app.waitFor("Opened: pdf");
  await app.keyboard.press("right");
  expect(app.shows("role:button[Remove]")).toBe(false);
  await app.keyboard.press("left");
  await app.waitFor("role:button[Remove]");
  await app.keyboard.press("left");
  expect(app.shows("role:button[Remove]")).toBe(false);
  await app.keyboard.press("x");
  await app.keyboard.press("right");
  await app.waitFor("role:button[Remove]");
  await app.keyboard.press("right");
  await app.keyboard.press("y");
  await app.keyboard.press("enter");
  expect(JSON.parse(app.texts().find((text) => text.startsWith("["))!)).toEqual([
    "Before x",
    { type: "attachment", id: "pdf", name: "spec.pdf" },
    "y after",
  ]);
});

test("RetryOrRemove keeps the selected failed card open for retry then restores editor focus on removal", async () => {
  const app = await start();
  await app.press("Failed draft");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.keyboard.press("backspace");
  await app.waitFor("role:button[Retry]");
  expect(app.shows("Too large · 48 MB")).toBe(true);
  await app.press("role:button[Retry]");
  await app.waitFor("Retried: failed");
  await app.press("role:button[Remove]");
  await app.keyboard.press("x");
  await app.waitUntil(() =>
    app.texts().some((text) => text.startsWith("Draft: ") && JSON.parse(text.slice(7)).at(-1) === " x"),
  );
  expect(
    JSON.parse(
      app
        .texts()
        .find((text) => text.startsWith("Draft: "))!
        .slice(7),
    ),
  ).toEqual([{ type: "attachment", id: "ready", name: "notes.pdf" }, " x"]);
});

test("SelectChip typing inserts after the selected file instead of replacing it", async () => {
  const app = await start();
  await app.press("File draft");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  for (let i = 0; i < 6; i++) await app.keyboard.press("left");
  await app.keyboard.press("backspace");
  await app.waitFor("role:button[Remove]");
  await app.keyboard.press("x");
  await app.waitUntil(() => !app.shows("role:button[Remove]"));
  await app.keyboard.press("enter");
  expect(JSON.parse(app.texts().find((text) => text.startsWith("["))!)).toEqual([
    "Before ",
    { type: "attachment", id: "pdf", name: "spec.pdf" },
    "x after",
  ]);
});
test("SelectChip second Backspace removes the selected file and Undo restores it", async () => {
  const app = await start();
  await app.press("File draft");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  for (let i = 0; i < 6; i++) await app.keyboard.press("left");
  await app.keyboard.press("backspace");
  await app.waitFor("role:button[Remove]");
  await app.keyboard.press("backspace");
  await app.waitUntil(() => !app.shows("role:button[Remove]"));
  await app.keyboard.press("mod+z");
  await app.press("label:Send");
  expect(JSON.parse(app.texts().find((text) => text.startsWith("["))!)).toEqual([
    "Before ",
    { type: "attachment", id: "pdf", name: "spec.pdf" },
    " after",
  ]);
});
