// Source MathWide requires a keyboard-focusable bounded horizontal formula scroller.
import { open, test, expect } from "nsh/test";
test("MathWide bounds the answer and exposes a focusable horizontal formula", async () => {
  using app = await open("./fixtures/markdown-wide-math.tsx", { platform: "macos", width: 640, height: 480 });
  const group = "role:group[Formula]";
  expect(app.layout("id:formula-answer")!.width).toBeLessThanOrEqual(288);
  expect(app.layout(group)!.width).toBeLessThanOrEqual(288);
  const formula = "text:" + app.texts()[0];
  const before = app.layout(formula)!.x;
  await app.scroll(group, 200);
  expect(app.layout(formula)!.x).toBeLessThan(before);
});
