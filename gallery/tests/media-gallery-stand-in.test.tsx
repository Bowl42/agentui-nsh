// Inspects native stand-in geometry once the source arrives and removes both layers after decoding.
// agentui's: an image said `done` with no address cannot be shown (its failure, named; the TSX
// library showed its stand-ins there); once its address is given, its thumbnail over its
// placeholder stand in until it has loaded.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("StandIn retains thumbnail and placeholder layers until the full image loads", async () => {
  const headless = await isHeadless();
  using app = await open("./fixtures/media-gallery-stand-in.tsx", { platform: "macos", width: 784, height: 800 });
  expect(app.shows("role:image[Acme image]")).toBe(true);
  expect(app.count("id:gallery-thumbnail-placeholder")).toBe(0);
  await app.press("Release full source");
  expect(app.shows("id:gallery-thumbnail-placeholder")).toBe(true);
  expect(app.shows("id:gallery-blurred-placeholder")).toBe(true);
  const box = app.layout("role:button[Acme image]")!;
  expect(box.width).toBe(342);
  expect(Math.abs(box.height - (342 * 9) / 16)).toBeLessThan(1);
  if (headless) {
    console.log("Final placeholder removal requires native Image decoding; checked on macOS.");
    return;
  }
  await app.press("Finish decode");
  await app.waitUntil(() => app.count("id:gallery-thumbnail-placeholder") === 0);
  expect(app.count("id:gallery-blurred-placeholder")).toBe(0);
  expect(app.viewStyle("id:gallery-thumbnail-image")!.opacity).toBe(1);
});
