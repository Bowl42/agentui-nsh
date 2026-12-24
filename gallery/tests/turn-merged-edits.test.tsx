// Pins merged file-row identity, sorted hunks, five-line previews and the all-lines action.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
import { turnEdits, mergedEditDiff } from "../../src/internal/turn-edits";
import { agentTurnFolds, type AgentTurnPart } from "../../src/components/agent-turn";
test("merged edits keep one row and expand sorted diff hunks", async () => {
  using app = await open("./fixtures/turn-merged-edits.tsx", { platform: "macos", width: 800, height: 1000 });
  expect(app.shows("id:edit-b")).toBe(false);
  expect(app.shows("id:edit-c")).toBe(false);
  expect(app.accessibility("id:edit-a")?.name).toContain("Edited app.ts");
  expect(app.texts()).toContain("4 edits · +47 −4");
  await app.press("id:edit-a");
  await app.waitFor("role:button[Show all 51 lines]");
  expect(app.shows("text:after10")).toBe(true);
  expect(app.spanStyle("text:after10").fontSize).toBe(12);
  expect(app.shows("text:extra40")).toBe(false);
  await app.press("role:button[Show all 51 lines]");
  expect(app.shows("text:extra80")).toBe(true);
  expect(app.layout("text:after10")!.y).toBeLessThan(app.layout("text:@@ 40 sample40")!.y);
  expect(app.layout("text:after40")!.y).toBeLessThan(app.layout("text:@@ 60 sample60")!.y);
  expect(app.texts().filter((text) => text.startsWith("@@ "))).toEqual([
    "@@ 10 sample10",
    "@@ 40 sample40",
    "@@ 60 sample60",
    "@@ 80 sample80",
  ]);
  for (const [before, after] of [
    [10, 40],
    [40, 60],
    [60, 80],
  ])
    expect(app.layout(`text:after${after}`)!.y).toBeGreaterThan(app.layout(`text:after${before}`)!.y);
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/turn-merged-edits-${scheme}.png`);
    }
});
test("merged edits stop at prose and retain live calls independently", () => {
  const edit = (id: string): AgentTurnPart => ({ type: "tool", id, kind: "edit", path: "src/app.ts", status: "done" });
  const parts: AgentTurnPart[] = [
    edit("a"),
    { type: "tool", id: "check", kind: "command", status: "done", command: "acme check" },
    edit("b"),
    { ...edit("live"), status: "running" } as AgentTurnPart,
    { type: "content", id: "prose", content: "Next" },
    edit("c"),
  ];
  expect(turnEdits(parts).map((group) => group.calls.map((call) => call.id))).toEqual([["a", "b"]]);
  expect(mergedEditDiff(turnEdits(parts)[0]!)).toEqual([]);
  expect(agentTurnFolds({ id: "turn", parts }, "b")).toEqual(["turn:work", "a:run", "a"]);
});
