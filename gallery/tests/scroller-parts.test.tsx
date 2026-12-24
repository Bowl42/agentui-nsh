// Ports ScrollToPart to a native row that starts outside the recycling window.
import { expect, open, test } from "nsh/test";
test("ScrollToPart places an offscreen nested target sixteen points below the viewport", async () => {
  const app = await open("./fixtures/scroller-parts.tsx", { width: 800, height: 600 });
  await app.press("Step 9");
  await app.wait(150);
  expect(Math.abs(app.layout("id:row-20:step-9")!.y - app.layout("id:viewport")!.y - 16)).toBeLessThan(1.5);
  await app.press("Other part");
  await app.wait(150);
  expect(Math.abs(app.layout("id:row-5:step-2")!.y - app.layout("id:viewport")!.y - 16)).toBeLessThan(1.5);
});

test("Highlight reaches its keyed message and clears after the native color fade", async () => {
  const app = await open("./fixtures/scroller-parts.tsx", { width: 800, height: 600 });
  await app.press("Highlight");
  expect(Math.abs(app.layout("id:viewport:message:row-20")!.y - app.layout("id:viewport")!.y)).toBeLessThan(1.5);
  await app.wait(1300);
  expect(app.viewStyle("id:viewport:message:row-20")!.backgroundColor ?? null).toBe(null);
});
