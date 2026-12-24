// Tests settled Clamp row positions across repeated upward steps; presentation frames remain a separate gap.
import { expect, open, test } from "nsh/test";
test("KeepsPlaceClamped has no delayed correction after fifty upward steps", async () => {
  const app = await open("./fixtures/scroller-clamped.tsx", { width: 900, height: 700 });
  await app.scroll("id:viewport", -1000);
  for (let step = 0; step < 50; step++) {
    await app.scroll("id:viewport", -150);
    const id =
      Number(
        app
          .texts()
          .find((text) => text.startsWith("position "))!
          .slice(9),
      ) + 1;
    const selector = `id:viewport:message:${id}`;
    const before = app.layout(selector)!.y;
    await app.wait(34);
    expect(Math.abs(app.layout(selector)!.y - before)).toBeLessThan(1.5);
  }
}, 120000);
