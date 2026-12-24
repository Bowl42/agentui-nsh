// Source wrap stories exercise native toggle state and actual expanded line geometry.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/markdown-controls.tsx", { platform: "macos", width: 640, height: 1000 });
test("CodeWrap toggles long fenced lines in both directions", async () => {
  using app = await start();
  await app.waitFor("role:button[Wrap lines]");
  expect(app.accessibility("role:button[Wrap lines]")!.pressed).toBe("false");
  const code = app.texts().find((t) => t.startsWith("const sample"))!;
  const before = app.layout("text:" + code)!.height;
  await app.press("role:button[Wrap lines]");
  expect(app.accessibility("role:button[Wrap lines]")!.pressed).toBe("true");
  // Wrapped, agentui's code is its colored lines, a token a span: the line's long string is
  // measured.
  await app.waitUntil(() => app.texts().some((t) => t.startsWith('"A long acme')));
  const string = app.texts().find((t) => t.startsWith('"A long acme'))!;
  expect(app.layout("text:" + string)!.height).toBeGreaterThan(before);
  await app.wait(300);
  await app.press("role:button[Wrap lines]");
  await app.waitUntil(() => app.accessibility("role:button[Wrap lines]")!.pressed === "false");
});
for (const [kind, label] of [
  ["default", "Wrap source"],
  ["short", "Wrap lines"],
  ["default-short", "Wrap lines"],
])
  test("CodeWrap " + kind + " exposes only the long fence toggle", async () => {
    using app = await start();
    await app.press("role:button[" + kind + "]");
    await app.waitFor("role:button[" + label + "]");
    expect(app.count("role:button[" + label + "]")).toBe(1);
    expect(app.accessibility("role:button[" + label + "]")!.pressed).toBe(String(kind !== "short"));
    if (kind === "short") {
      await app.press("role:button[" + label + "]");
      expect(app.accessibility("role:button[" + label + "]")!.pressed).toBe("true");
    }
  });
test("Streaming preserves two unfinished list items", async () => {
  using app = await start();
  await app.press("role:button[streaming]");
  expect(app.texts().join("\n")).toContain("read the file");
  expect(app.texts().join("\n")).toContain("run the tes");
});
test("StreamingCaret follows the answer and disappears when animation stops", async () => {
  using app = await start();
  await app.press("role:button[caret]");
  expect(app.texts().join("")).toContain("▋");
  await app.press("role:button[Finish]");
  expect(app.texts().join("")).not.toContain("▋");
});
test("TableStreamingRows withholds partial headers and rows but preserves fence pipes", async () => {
  using app = await start();
  await app.press("role:button[rows]");
  const text = app.texts().join("\n");
  expect(text).toContain("Compare them.");
  expect(text).not.toContain("Dedicated");
  expect(text).toContain("Basic");
  expect(text).toContain("| c");
  expect(app.texts().filter((t) => t === "1 row · 2 columns").length).toBe(1);
});
