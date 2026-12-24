// Pins the source portrait-video cap independently of native decoding and playback.
import { expect, open, test } from "nsh/test";
test("TallVideo caps the portrait frame at 400 points while landscape follows its ratio", async () => {
  using app = await open("./fixtures/media-video-shape.tsx", { platform: "macos", width: 640, height: 1800 });
  expect(app.layout("id:portrait >> id:media-video-frame")!.height).toBe(400);
  expect(app.layout("id:portrait")!.height).toBeLessThan(560);
  const wide = app.layout("id:landscape >> id:media-video-frame")!;
  expect(Math.abs(wide.height - (wide.width * 9) / 16)).toBeLessThan(1);
});
