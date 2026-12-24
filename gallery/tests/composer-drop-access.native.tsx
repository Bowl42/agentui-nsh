// scripts/test-composer-drop.ts supplies real temporary files on macOS.
import { test, open, expect } from "nsh/test";

test("Composer grants access to the dropped file before onDropFiles", async () => {
  using app = await open("./fixtures/composer-drop-access.tsx", { platform: "macos" });
  await app.waitFor("id:composer:editor");
  await app.dropFiles("id:composer:editor", ["SAMPLE_FILE_URI"]);
  await app.waitFor("Finished");
  expect(app.accessibility("id:result")!.name).toBe(
    JSON.stringify({ size: 7, bytes: [104, 101, 108, 108, 111, 33, 10] }),
  );
});

test("Composer grants access to the pasted file before onAddFiles", async () => {
  using app = await open("./fixtures/composer-drop-access.tsx", { platform: "macos" });
  await app.waitFor("id:composer:editor");
  await app.paste("id:composer:editor", { uris: ["PASTED_FILE_URI"] });
  await app.waitFor("Added");
  expect(app.accessibility("id:result")!.name).toBe(
    JSON.stringify({ size: 7, bytes: [104, 101, 108, 108, 111, 33, 10] }),
  );
});
