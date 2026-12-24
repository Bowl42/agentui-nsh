// Verifies image geometry and source failed-tile accessible description and actions.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("Images keeps horizontal and media-only vertical picture dimensions", async () => {
  const headless = await isHeadless();
  using app = await open("./fixtures/attachment-images.tsx", { platform: "macos" });
  expect(app.layout("id:horizontal-image")!.width).toBe(40);
  expect(app.layout("id:vertical-image")!.width).toBe(78);
  if (!headless) await app.waitUntil(() => app.texts().includes("Picture loaded"));
});
test("TileStates names failure details and keeps retry and removal visible", async () => {
  using app = await open("./fixtures/attachment-images.tsx", { platform: "macos" });
  expect(app.accessibility("role:button[Failed.png]")!.description).toBe("Upload failed. Try again.");
  expect(app.shows("Retry Failed.png")).toBe(true);
  expect(app.shows("Remove Failed.png")).toBe(true);
  expect(app.viewStyle("id:failed-actions")!.opacity).toBe(1);
  expect(app.shows("Uploading image")).toBe(true);
});
