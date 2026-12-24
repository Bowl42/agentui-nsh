// Verifies full-source selection for a single image and phone message-width containment.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
import { openPhone } from "./phone";
test("ServedSingle displays the full source rather than its one-pixel thumbnail", async () => {
  if (await isHeadless()) {
    console.log("Natural image decode is verified on macOS; headless Image has no decoded dimensions.");
    return;
  }
  using app = await open("./fixtures/media-source-choice.tsx", { platform: "macos", width: 784, height: 1000 });
  await app.waitUntil(() => app.layout("role:button[Full source]")?.width === 160);
  expect(app.layout("role:button[Full source]")!.height).toBe(90);
});
test("Phone keeps finished and pending generated cards within the message width", async () => {
  using app = await openPhone("./fixtures/media-source-choice.tsx", { width: 390, height: 1000 });
  if (!app) return;
  for (let i = 0; i < 2; i++) expect(app.layout(`id:phone-generated:card:${i}`)!.width).toBeLessThanOrEqual(358);
});
