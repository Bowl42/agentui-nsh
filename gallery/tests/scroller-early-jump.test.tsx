// Checks the source WindowedBeforeMeasured sequence against native recycling and estimated heights.
import { expect, open, test } from "nsh/test";
test("jump before first measurement reaches the requested keyed row and offset", async () => {
  const app = await open("./fixtures/scroller-early-jump.tsx", { width: 900, height: 700 });
  await app.wait(150);
  const row = app.layout("id:sample-50");
  expect(row).not.toBeNull();
  expect(Math.abs(row!.y - app.layout("id:viewport")!.y + 17)).toBeLessThan(1.5);
});
