// Native decoding failures leave a named thumbnail that still opens an aspect-sized failure surface.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("Failed preserves the image name and opens an aspect-sized failure surface", async () => {
  if (await isHeadless()) {
    console.log("Image decoding failures require the native target; headless Image does not decode files.");
    return;
  }
  using app = await open("./fixtures/media-image-failed.tsx", { platform: "macos", width: 784, height: 800 });
  // Single non-compact failed image uses `id:media-gallery-failed` and agentui's wording
  // (`agentui/src/components/media-viewer.tsx:122` & `media-gallery.tsx`, af666c4).
  await app.waitFor("id:media-gallery-failed");
  expect(app.accessibility("id:media-gallery-failed")!.name).toBe("Acme failed image");
  await app.press("role:button[Acme failed image]");
  await app.waitFor("id:gallery-image-failed");
  const box = app.layout("id:gallery-image-failed")!;
  expect(Math.abs(box.width / box.height - 16 / 9)).toBeLessThan(0.02);
  expect(app.shows("text:This image cannot be shown")).toBe(true);
  expect(app.accessibility("id:gallery-image-failed")!.name).toBe("Acme failed image");
});
