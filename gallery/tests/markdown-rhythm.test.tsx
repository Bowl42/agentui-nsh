// Ports Rhythm's block gaps, grid-aligned lines and inline/table typography assertions.
import { open, test, expect } from "nsh/test";
test("Rhythm keeps paragraph heading and list gaps on the four-point grid", async () => {
  using app = await open("./fixtures/markdown-rhythm.tsx", { platform: "macos", width: 900, height: 900 });
  const box = (text: string) => app.layout("text:" + text)!;
  const gap = (a: string, b: string) => box(b).y - box(a).y - box(a).height;
  expect(gap("The deploy is slower since Tuesday.", "It waits on the cache.")).toBe(12);
  expect(gap("It waits on the cache.", "Cause")).toBe(24);
  expect(gap("Cause", "Detail")).toBe(24);
  expect(gap("Detail", "The build step runs twice:")).toBe(8);
  expect(gap("once for the app", "once for the worker")).toBe(4);
  for (const text of [
    "The deploy is slower since Tuesday.",
    "It waits on the cache.",
    "The build step runs twice:",
    "once for the app",
    "once for the worker",
  ])
    expect(box(text).height % 4).toBe(0);
  expect(app.spanStyle("text:The build step runs twice: >> text:build").fontSize).toBe(13);
  expect(app.spanStyle("text:Step").fontSize).toBe(12);
  expect(app.accessibility("role:header[Cause]")!.level).toBe(2);
});
