// Grid failure uses the thumbnail source; opening still loads the full source independently.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("Served opens the full image even when its thumbnail cannot load", async () => {
  const headless = await isHeadless();
  using app = await open("./fixtures/media-served.tsx", { platform: "macos", width: 784, height: 800 });
  if (headless) await app.failImages("asset:/missing-thumbnail.png");
  await app.waitFor("id:gallery-thumbnail-failed");
  await app.press("role:button[Full image]");
  // agentui's image has no size till it loads (no width or height given), and the headless
  // runner loads none: it is in the viewer, named, not yet shown.
  await app.waitFor("role:dialog[Full image]");
  if (headless)
    expect(app.accessibility("role:dialog")!.children.some((c) => c.role === "image" && c.name === "Full image")).toBe(
      true,
    );
  else await app.waitFor("id:gallery-viewer-image");
  expect(app.count("id:gallery-image-failed")).toBe(0);
  if (!headless) {
    await app.waitUntil(() => app.layout("id:gallery-viewer-image")?.width === 160);
    expect(app.layout("id:gallery-viewer-image")!.height).toBe(90);
  }
});
