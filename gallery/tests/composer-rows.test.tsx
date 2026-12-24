// Compact row geometry, overflow, and keyboard removal follow the source row stories.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-rows.tsx", { platform: "macos", width: 640, height: 540 });
test("Row keeps compact chips on one line and reveals overflow", async () => {
  const app = await start();
  await app.waitFor("label:Show 4 more");
  const first = app.layout("id:attachment:file-0")!,
    second = app.layout("id:attachment:file-1")!,
    more = app.layout("label:Show 4 more")!;
  expect(first.height).toBe(24);
  const name = app.layout("id:attachment:file-0:name")!;
  // agentui's chip shows a file's detail ("12 pages") after its name and
  // hugs both; the TSX library's left the detail out (under 152 points).
  const detail = app.layout("id:attachment:file-0:detail")!;
  expect(first.width).toBeLessThanOrEqual(256);
  expect(first.width - name.width - detail.width).toBeLessThanOrEqual(64);
  expect(second.x - (first.x + first.width)).toBe(8);
  const last = app.layout("id:attachment:file-2")!;
  expect(more.x - (last.x + last.width)).toBe(8);
  expect(app.spanStyle("text:notes-1.pdf").fontSize).toBe(12);
  expect(first.y).toBe(second.y);
  expect(first.y).toBe(more.y);
  expect(more.height).toBe(24);
  await app.press("label:Show 4 more");
  await app.waitFor("id:attachment:file-6");
  await app.press("label:Remove notes-1.pdf");
  await app.waitUntil(() => !app.shows("id:attachment:file-0"));
  await app.keyboard.press("backspace");
  await app.waitUntil(() => !app.shows("id:attachment:file-1"));
  await app.press("label:Send");
  const value = JSON.parse(app.texts().find((text) => text.startsWith("["))!);
  expect(value.length).toBe(6);
  expect(value.at(-1)).toBe("Review the files");
});
test("AttachmentTiles keeps 64 point images scrolling separately from file cards", async () => {
  const app = await start();
  await app.press("Tiles");
  await app.waitFor("id:attachment:image-0");
  const tile = app.layout("id:attachment:image-0")!;
  expect(tile.width).toBe(64);
  expect(tile.height).toBe(64);
  const next = app.layout("id:attachment:image-1")!;
  expect(next.x - tile.x).toBe(72);
  expect(app.layout("id:attachment:image-8")!.x).toBeGreaterThan(app.layout("id:composer:attachment-tiles")!.width);
  expect(app.shows("id:attachment:file-0")).toBe(true);
  await app.press("label:Screenshot 1.png");
  await app.waitFor("Opened: image-0");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.waitUntil(() => !app.shows("id:attachment:image-0"));
  await app.keyboard.press("backspace");
  await app.waitUntil(() => !app.shows("id:attachment:image-1"));
});
test("failed row image retains its error and Retry while expanded cards remain removable", async () => {
  const app = await start();
  await app.press("Tiles");
  await app.waitFor("label:Retry Screenshot 2.png");
  expect(app.accessibility("label:Screenshot 2.png")?.description).toBe("Too large · 48 MB");
  await app.press("label:Retry Screenshot 2.png");
  await app.waitFor("Retried: image-1");
  await app.keyboard.press("backspace");
  await app.waitUntil(() => !app.shows("id:attachment:image-1"));
  await app.press("label:Show 4 more");
  await app.press("label:Remove notes-3.pdf");
  await app.waitUntil(() => !app.shows("id:attachment:file-2"));
});
test("RowFiles picks images and cards expands overflow retries and removes without losing text", async () => {
  const app = await start();
  await app.press("Empty row");
  await app.press("label:Attach files");
  await app.waitFor("label:Show 3 more");
  for (const id of [0, 3, 5, 6]) expect(app.shows(`id:attachment:picked-${id}`)).toBe(true);
  await app.press("label:Show 3 more");
  await app.press("label:Remove notes.txt");
  await app.waitUntil(() => !app.shows("id:attachment:picked-2"));
  await app.press("label:Retry logo.png");
  await app.waitFor("Retried: picked-6");
  await app.keyboard.press("backspace");
  await app.waitUntil(() => !app.shows("id:attachment:picked-6"));
  await app.press("label:Send");
  const value = JSON.parse(app.texts().find((text) => text.startsWith("["))!);
  expect(value.filter((part: any) => part.type === "attachment").length).toBe(8);
  expect(
    value
      .filter((part: any) => typeof part === "string")
      .join("")
      .trim(),
  ).toBe("Review the files");
});
