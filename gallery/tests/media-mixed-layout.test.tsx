// Pins thumbnail runs and recording row boundaries without opening an actual recording.
import { expect, open, test } from "nsh/test";
test("Mixed keeps consecutive images together and recordings on separate rows", async () => {
  using app = await open("./fixtures/media-mixed-layout.tsx", { platform: "macos", width: 784, height: 1000 });
  const boxes = [0, 1, 2, 3].map((i) => app.layout(`id:mixed:card:${i}`)!);
  expect(boxes[0].y).toBe(boxes[1].y);
  expect(boxes[1].x).toBeGreaterThan(boxes[0].x + boxes[0].width);
  expect(boxes[2].y).toBeGreaterThan(boxes[0].y + boxes[0].height);
  expect(boxes[3].y).toBeGreaterThan(boxes[2].y + boxes[2].height);
  expect(boxes[2].width).toBe(560);
  await app.press("First screenshot");
  await app.waitFor("role:dialog[First screenshot]");
  expect(app.texts()).toContain("1 of 2");
  await app.press("Next image");
  expect(app.shows("role:dialog[Second screenshot]")).toBe(true);
});
