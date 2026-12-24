// Exercises bounded long-run disclosure through Markdown, preserving whole-source copy.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/markdown-long-runs.tsx", { platform: "macos", width: 640, height: 1000 });
async function boundedLayout(app: Awaited<ReturnType<typeof open>>) {
  const delivered = () => {
    const values = app
      .texts()
      .find((text) => text.startsWith("Layout: "))!
      .slice(8)
      .split(" ");
    return { revision: Number(values[0]), elapsed: Number(values[1]) };
  };
  for (let i = 0; i < 3; i++) {
    const before = delivered().revision;
    const width = app.layout("id:answer")!.width;
    await app.press("role:button[Measure layout]");
    await app.waitUntil(() => delivered().revision > before);
    expect(app.layout("id:answer")!.width).toBe(width === 384 ? 382 : 384);
    expect(delivered().elapsed).toBeGreaterThanOrEqual(0);
    // Parallel headless runs share CPU: retain only an order-of-magnitude guard.
    expect(delivered().elapsed).toBeLessThan(500);
  }
}
test("InAnAnswer folds a 256 KiB run and reveals sixteen KiB per press", async () => {
  using app = await start();
  await app.waitFor("role:button[Show 261,632 more characters]");
  expect(app.spanStyle("text:" + "a".repeat(512) + "…").fontSize).toBe(16);
  expect(app.spanStyle("text:" + "a".repeat(512) + "…").lineHeight).toBe(28);
  expect(app.layout("id:answer")!.width).toBeLessThanOrEqual(384);
  await boundedLayout(app);
  await app.press("role:button[Copy all]");
  expect(app.clipboard()).toBe("a".repeat(256 * 1024));
  await app.press("role:button[Show 261,632 more characters]");
  await app.waitFor("role:button[Show 245,248 more characters]");
});
test("Base64 folds both inline code and prose without expanding the lane", async () => {
  using app = await start();
  await app.press("role:button[base64]");
  const preview = "text:" + "YWJjZGVm".repeat(64) + "…";
  expect(app.spanStyle(preview + " >> nth=0").fontSize).toBe(13);
  expect(app.spanStyle(preview + " >> nth=1").fontSize).toBe(16);
  const names = JSON.stringify(app.accessibility());
  expect(names.split("Show 261,632 more characters").length).toBeGreaterThanOrEqual(3);
  expect(app.layout("id:answer")!.width).toBeLessThanOrEqual(384);
  expect(app.layout("id:answer")!.height).toBeLessThan(1500);
  await boundedLayout(app);
});
test("Streamed bounds every eight KiB chunk through 128 KiB", async () => {
  using app = await start();
  await app.press("role:button[stream]");
  for (let i = 1; i <= 16; i++) {
    await app.press("role:button[Next chunk]");
    await app.waitFor(`role:button[Show ${(i * 8192 - 512).toLocaleString("en")} more characters]`);
    expect(app.layout("id:answer")!.height).toBeLessThan(1000);
    expect(app.layout("id:answer")!.width).toBeLessThanOrEqual(384);
  }
  await boundedLayout(app);
});
test("InALink truncates only the visible address without disclosure controls", async () => {
  using app = await start();
  await app.press("role:button[link]");
  const visible = app.texts().find((t) => t.startsWith("See "))!;
  expect(visible.length).toBeLessThan(600);
  await boundedLayout(app);
  expect(JSON.stringify(app.accessibility())).not.toContain("more characters");
  expect(app.layout("id:answer")!.width).toBeLessThanOrEqual(384);
});
