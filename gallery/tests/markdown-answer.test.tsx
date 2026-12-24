// Source Answer retains the mixed hierarchy, close list rhythm, hanging nested text and code actions.
import { open, test, expect } from "nsh/test";
test("Answer keeps mixed prose list hierarchy and code actions", async () => {
  using app = await open("./fixtures/markdown-answer.tsx", { platform: "macos", width: 900, height: 1300 });
  const first = app.layout("text:" + app.texts().find((t) => t.startsWith("I checked"))!)!;
  expect(app.layout("text:What it covers")!.y - first.y - first.height).toBe(12);
  const limits = app.layout("text:Limits: size, entry count and age, plus a cap per route.")!;
  const eviction = app.layout("text:Eviction: least recently used, the same for every route.")!;
  expect(eviction.y - limits.y - limits.height).toBe(4);
  const nested = app.layout("text:" + app.texts().find((t) => t.startsWith("Everything the old"))!)!;
  expect(nested.height).toBeGreaterThan(28);
  const marker = app.layout("text:◦ >> nth=0")!;
  expect(marker.x + marker.width).toBeLessThan(nested.x);
  expect(app.spanStyle("text:What it can't do yet").fontSize).toBe(18);
  expect(app.spanStyle("text:" + app.texts().find((t) => t.startsWith("I checked"))!).fontSize).toBe(16);
  expect(app.texts()).toContain("ts");
  expect(app.count("role:button[Copy]")).toBe(1);
  expect(app.spanStyle("text:src/cache/config.ts").fontFamily).toContain("monospace");
});
