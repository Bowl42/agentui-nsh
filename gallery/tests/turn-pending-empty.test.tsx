// agentui: a running turn with nothing come yet is one line, the spinner beside "Working · 6s", no fold title.
import { test, open, expect } from "nsh/test";
test("an empty running turn is one pending line; once something comes, the work title returns", async () => {
  using app = await open("./fixtures/turn-pending-empty.tsx", { platform: "macos", width: 800, height: 400 });
  expect(app.count("id:empty:work")).toBe(0);
  expect(app.count("id:empty:work:header")).toBe(0);
  const line = app.layout("id:empty:work:pending")!;
  expect(line.height).toBe(28);
  // Nothing above it: the line is the turn's top, no gap left by its empty parts.
  expect(line.y).toBe(app.layout("id:empty-turn")!.y);
  expect(app.layout("id:empty-turn")!.height).toBe(28);
  expect(app.texts()).toContain("Working");
  // A turn that has said something keeps its title, as agentui's (all of it is work while it runs).
  expect(app.count("id:said:work")).toBe(1);
});
