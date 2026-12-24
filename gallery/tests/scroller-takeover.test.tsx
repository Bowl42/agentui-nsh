// Checks settled end following through repeated source Takeover request/response cycles.
import { expect, open, test } from "nsh/test";
test("Takeover keeps the settled end through request viewport changes and streaming", async () => {
  const app = await open("./fixtures/scroller-takeover.tsx", { width: 900, height: 700 });
  const gap = () =>
    Number(
      app
        .texts()
        .find((text) => text.startsWith("distance "))!
        .slice(9),
    );
  for (let request = 0; request < 3; request++) {
    await app.press("Request");
    expect(Math.abs(gap())).toBeLessThan(1.5);
    await app.press("Allow once");
    expect(Math.abs(gap())).toBeLessThan(1.5);
    expect(app.texts().includes(`Completed ${request + 1}`)).toBe(true);
  }
});
