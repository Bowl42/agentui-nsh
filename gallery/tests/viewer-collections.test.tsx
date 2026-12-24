// Collection tests exercise native recycling, filtering, selection and modal cancellation.
import { test, open, expect } from "nsh/test";
import { zoomButton } from "./viewer-zoom";
test("CSV preserves quoted delimiters and multiline values", async () => {
  using app = await open("./fixtures/viewer-collections-csv.tsx", { platform: "macos" });
  expect(JSON.parse(app.accessibility("id:result")!.name)).toEqual([
    ["name", "value"],
    ["acme, inc", "line 1\nline 2"],
    ['a"b', "2"],
  ]);
});
test("virtual list and grid jump to recycled end cells", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:virtual-list");
  await app.press("role:button[Jump to last]");
  await app.wait(300);
  expect(app.texts()).toContain("Item 10000");
  await app.press("id:page:virtual-grid");
  await app.press("role:button[Jump to last]");
  await app.wait(300);
  expect(app.texts()).toContain("Tile 240");
});
test("files filter retains matching ancestors and Escape clears it", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:files-viewer");
  await app.press("role:button[Filter]");
  await app.type("id:files-filter", "app.test");
  expect(app.texts()).toContain("app.test.ts");
  expect(app.texts()).not.toContain("README.md");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("README.md");
});
test("folder cancel leaves result untouched and choose commits", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:folder-picker");
  await app.press("role:button[Choose folder]");
  await app.press("role:button[Cancel]");
  expect(app.texts()).toContain("No folder chosen");
  await app.press("role:button[Choose folder]");
  await app.press("role:button[Choose]");
  expect(app.texts()).toContain("Chosen acme");
});
test("table filtering and app-owned send", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:table-viewer");
  await app.press("role:button[Filter rows]");
  await app.type("id:table-filter", "example");
  expect(app.texts()).toContain("example");
  expect(app.texts()).not.toContain("sam");
  await app.press("role:button[Add to chat]");
  expect(app.texts()).toContain("Sent table");
});
test("terminal stop and send are app callbacks", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:terminal-viewer");
  await app.press("role:button[Stop]");
  expect(app.texts()).toContain("Stopped");
  expect(app.enabled("role:button[Stop]")).toBe(false);
  await app.press("role:button[Send output to chat]");
  expect(app.texts()).toContain("Sent Build");
});
test("viewer overlay respects sibling boundaries and dismisses", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:viewer-overlay");
  await app.press("role:button[Open preview]");
  // agentui's labels ("Previous image", "Next image"): the gallery's overlay is the Rust port.
  expect(app.enabled("role:button[Previous image]")).toBe(false);
  await app.press("role:button[Next image]");
  expect(app.texts()).toContain("Second preview");
  expect(app.enabled("role:button[Next image]")).toBe(false);
  await app.press("role:button[Close]");
  expect(app.texts()).not.toContain("Second preview");
});
test("media zoom resets to fit and errors remain visible", async () => {
  let app;
  try {
    app = await open("../App.tsx", {
      platform: "macos",
      modules: { nsh: { "Image.getSize": () => ({ width: 128, height: 96 }) } },
    });
  } catch (error) {
    if (!String(error).includes("unsupported") && !String(error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
    app = await open("../App.tsx", { platform: "macos" });
  }
  await app.press("id:page:media-viewer");
  // On the Rust viewer (agentui's composition): its image and ViewerZoom, the zoom's button
  // named by its value; an image of no address says agentui's words (agentui has no `error`).
  // The page's viewer takes marks (`onMark`), so its image is agentui's image editor's.
  const image = "id:image-editor-image";
  await app.waitFor(image);
  const fitted = app.layout(image)!.width;
  await app.press(`${zoomButton(app)} >> nth=0`);
  await app.press("text:Zoom in");
  expect(app.layout(image)!.width > fitted).toBe(true);
  await app.press(`${zoomButton(app)} >> nth=0`);
  await app.press("role:menuitemradio[Fit]");
  expect(app.layout(image)!.width).toBe(fitted);
  expect(app.texts()).toContain("This image cannot be shown");
});
