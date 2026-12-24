// Root geometry and state are inspectable; native track/thumb subparts have no test selectors.
import { test, open, expect } from "nsh/test";
for (const size of [12, 16, 20.5714])
  test(`switch frames follow reader size ${size} and keep their values`, async () => {
    const app = await open("fixtures/switch-reader.tsx", { platform: "macos" });
    await app.press(`role:button[Reader ${size}]`);
    await app.wait(50);
    expect(Math.abs(app.spanStyle("text:Reader text")!.fontSize - (14 * size) / 16)).toBeLessThan(0.01);
    for (const label of ["Default off", "Default on", "Small off", "Small on"]) {
      const frame = app.layout(`role:switch[${label}]`)!;
      // The thumb and track scale in rem. The border clearance stays in points.
      const small = label.startsWith("Small");
      const thumb = size * (small ? 0.75 : 1);
      expect(Math.abs(frame.width - 2 * thumb)).toBeLessThanOrEqual(1);
      expect(Math.abs(frame.height - thumb - (small ? 2 : 2.4))).toBeLessThanOrEqual(1);
      expect(app.accessibility(`role:switch[${label}]`)!.checked).toBe(label.endsWith("on") ? "true" : "false");
    }
    try {
      await app.screenshot(`out/switch-reader-${size}.png`);
    } catch (e) {
      if (!String(e).includes("a screenshot needs a real platform")) throw e;
    }
  });
