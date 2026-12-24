// Guards source summary typography and shared launch text columns using native metrics.
import { open, test, expect } from "nsh/test";
test("turn summaries use muted regular 13pt and steered answers use 28pt lines", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 1000 });
  await app.press("id:page:agent-turn");
  const summaries = app
    .texts()
    .filter((t) => t.startsWith("Worked for") || t.startsWith("Working ·") || t === "Ran a command");
  expect(summaries.length).toBeGreaterThan(0);
  for (const text of summaries) {
    const style = app.spanStyle(`text:${text} >> nth=0`);
    expect(style.fontSize).toBe(13);
    expect(style.fontWeight).toBe(400);
    expect(style.color).toBe(app.spanStyle("text:Disconnected").color);
  }
  const answer = "text:The sample is now smaller.";
  expect(app.spanStyle(answer).fontSize).toBe(16);
  expect(app.layout(answer)!.height).toBe(28);
});
