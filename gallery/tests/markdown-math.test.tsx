// Native hosts typeset formulas; headless builds omit the math feature and test source fallback.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("MathInline MathBlock MathDark inherit prose ink in " + colorScheme, async () => {
    if (await isHeadless()) {
      console.log("SKIP: headless nsh-base is built without the math feature.");
      return;
    }
    using app = await open("./fixtures/markdown-math.tsx", { platform: "macos", width: 800, height: 900, colorScheme });
    expect(app.texts()).toContain("Energy is \ufffc.");
    expect(app.count("id:block >> role:group[Formula]")).toBe(0);
    expect(app.layout("id:block >> text:\ufffc")!.width).toBeLessThan(app.layout("id:block")!.width);
    expect(app.count("id:block >> text:\ufffc")).toBe(1);
    expect(app.spanStyle("id:inline >> text:\ufffc").color).toBe(app.spanStyle("text:Energy is").color);
    expect(app.spanStyle("id:block >> text:\ufffc").color).toBe(app.spanStyle("text:Energy is").color);
  });
test("MathFailed keeps malformed TeX visible in monospace", async () => {
  using app = await open("./fixtures/markdown-math.tsx", { platform: "macos", width: 800, height: 900 });
  expect(app.texts()).toContain("\\frac{1}{");
  expect(app.spanStyle("text:\\frac{1}{").fontFamily).not.toBe(app.spanStyle("text:Formula:").fontFamily);
  expect(app.count("id:failed >> text:\ufffc")).toBe(0);
});
test("MathStreaming shows unfinished source until the closing delimiter arrives", async () => {
  using app = await open("./fixtures/markdown-math.tsx", { platform: "macos", width: 800, height: 900 });
  expect(app.texts()).toContain("\\int_0^1 x^2");
  expect(app.count("id:streamed >> text:\ufffc")).toBe(0);
  await app.press("Complete formula");
  if (!(await isHeadless())) expect(app.count("id:streamed >> text:\ufffc")).toBe(1);
});
