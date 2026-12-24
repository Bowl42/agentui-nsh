// File byte handoff, acceptance and paste policy are tested through native editors.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-paste-files.tsx", { platform: "macos", width: 760, height: 640 });
test("Attach passes picked files through the app and retains inline order", async () => {
  const app = await start();
  await app.type("id:composer:editor", "Before ");
  await app.press("label:Attach files");
  await app.waitFor("Accepted: photo.png,spec.PDF,notes.txt");
  await app.type("id:composer:editor", "after");
  await app.keyboard.press("enter");
  const value = JSON.parse(
    app
      .texts()
      .filter((text) => text.startsWith("["))
      .at(-1)!,
  );
  expect(value[0]).toBe("Before ");
  expect(value.at(-1)).toBe(" after");
  expect(value.filter((part: any) => part.type === "attachment").length).toBe(3);
});
test("Accept rejects nonmatching MIME types after the picker returns", async () => {
  const app = await start();
  await app.press("Images and PDF");
  await app.press("Pick shortcut");
  await app.waitFor("Accepted: photo.png,spec.PDF");
  expect(app.shows("Rejected: notes.txt")).toBe(true);
  expect(app.shows("notes.txt cannot be attached.")).toBe(true);
});
test("PasteLongText makes a text file with exact bytes but preserves short text", async () => {
  const app = await start();
  await app.paste("id:composer:editor", { text: "Short." });
  const log = "line 1\nline 2\nline 3\nline 4\n";
  await app.paste("id:composer:editor", { text: log });
  await app.waitFor("Accepted: Pasted text.txt");
  expect(app.texts()).toContain(`Body: ${log}`);
  await app.keyboard.press("enter");
  expect(
    JSON.parse(
      app
        .texts()
        .filter((text) => text.startsWith("["))
        .at(-1)!,
    ),
  ).toEqual(["Short.", { type: "attachment", id: "file-0", name: "Pasted text.txt" }, " "]);
});
test("PasteLongTextNotTaken stays text when text files are rejected", async () => {
  const app = await start();
  await app.press("Images only");
  await app.paste("id:composer:editor", { text: "A long enough text." });
  await app.keyboard.press("enter");
  expect(app.texts()).toContain('["A long enough text."]');
  expect(app.shows("Accepted: ")).toBe(true);
});
test("AppTakesEvents suppresses the default text paste in both editors", async () => {
  const app = await start();
  await app.press("App takes paste");
  await app.paste("id:composer:editor", { text: "App payload" });
  await app.waitFor("Accepted: App handled paste");
  expect(app.texts()).toContain("[]");
  await app.press("Plain editor");
  await app.paste("id:composer:editor", { text: "Another payload" });
  expect(app.value("id:composer:editor")).toBe("");
});
test("pasted file bytes create an inline chip", async () => {
  const app = await start();
  await app.type("id:composer:editor", "See ");
  await app.paste("id:composer:editor", { files: ["tests/fixtures/paste-pixel.png"] });
  await app.waitFor("id:accepted");
  const filename = app
    .texts()
    .find((text) => text.startsWith("Accepted: "))!
    .slice(10);
  await app.keyboard.press("enter");
  expect(app.texts().join(" ")).toContain(`"name":"${filename}"`);
});
test("Paste keeps file order and the accompanying text exactly once", async () => {
  const app = await start();
  await app.type("id:composer:editor", "See ");
  await app.paste("id:composer:editor", { files: ["tests/fixtures/paste-pixel.png"], text: "for Q3" });
  await app.waitFor("id:accepted");
  const filename = app
    .texts()
    .find((text) => text.startsWith("Accepted: "))!
    .slice(10);
  await app.paste("id:composer:editor", { text: "!" });
  await app.keyboard.press("enter");
  expect(
    JSON.parse(
      app
        .texts()
        .filter((text) => text.startsWith("["))
        .at(-1)!,
    ),
  ).toEqual(["See ", { type: "attachment", id: "file-0", name: filename }, " for Q3!"]);
});
test("Paste retains three file batches and accompanying text in caret order", async () => {
  const app = await start();
  await app.type("id:composer:editor", "See ");
  for (let batch = 1; batch <= 3; batch++) {
    await app.paste("id:composer:editor", {
      files: ["tests/fixtures/paste-pixel.png"],
      ...(batch === 3 ? { text: "for Q3" } : {}),
    });
    await app.waitFor(`File batches: ${batch}`);
  }
  await app.paste("id:composer:editor", { text: "!" });
  expect(app.shows("File batches: 3")).toBe(true);
  await app.keyboard.press("enter");
  const value = JSON.parse(
    app
      .texts()
      .filter((text) => text.startsWith("["))
      .at(-1)!,
  );
  expect(value[0]).toBe("See ");
  expect(value[2]).toBe(" ");
  expect(value[4]).toBe(" ");
  expect(value[6]).toBe(" for Q3!");
  expect(value.filter((part: any) => part.type === "attachment").map((part: any) => part.id)).toEqual([
    "file-0",
    "file-1",
    "file-2",
  ]);
});
