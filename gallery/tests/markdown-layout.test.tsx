// Source CjkTable preserves a short label and a useful long-cell width while scrolling horizontally.
import { open, test, expect } from "nsh/test";
test("CjkTable keeps short labels on one line and scrolls long columns", async () => {
  using app = await open("./fixtures/markdown-layout.tsx", { platform: "macos", width: 900, height: 1100 });
  const short = "text:通信形式の型定義";
  const long = "text:四種類の形式の要求、応答、ストリームのイベントを、そのままの形で読み書きする";
  expect(app.layout(short)!.height).toBe(app.spanStyle(short).lineHeight);
  expect(app.layout(long)!.width).toBeGreaterThanOrEqual(192);
  const before = app.layout(short)!.x;
  await app.scroll(short, 200);
  expect(app.layout(short)!.x).toBeLessThan(before);
  expect(app.layout("id:cjk")!.width).toBeLessThanOrEqual(480);
});
