// Verifies stable native answer placement and tool disclosure across completion.
import { test, expect, open } from "nsh/test";
test("agent turn keeps the answer at the same position on completion", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:agent-turn");
  await app.waitFor("id:turn-answer");
  await app.press("id:thought:run");
  const before = app.layout("id:turn-answer");
  await app.press("id:turn-finish");
  await app.wait(200);
  const after = app.layout("id:turn-answer");
  expect(before !== null).toBe(true);
  expect(after !== null).toBe(true);
  expect(Math.abs(after!.y - before!.y)).toBeLessThan(1);
  expect(app.shows("text:Checks passed. The acme example is ready.")).toBe(true);
});
test("tool output opens with its last lines and reveals earlier output", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:agent-turn");
  await app.press("id:thought:run");
  await app.press("id:command");
  await app.waitFor("text:Show 2 earlier lines");
  await app.press("Show 2 earlier lines");
  expect(app.shows("text:Read configuration\nFound entry\nChecked imports\nChecked types\nPASS\nDone in 1s")).toBe(
    true,
  );
});
test("conversation loop exposes failure and retry", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:conversation-loop");
  await app.press("Fail");
  await app.waitFor("text:The connection ended");
  await app.press("Retry now");
  expect(app.shows("text:The connection ended")).toBe(false);
});

test("answer stays mounted and folded images use six columns", async () => {
  const app = await open("fixtures/agent-turn.tsx", { width: 720, height: 800, platform: "macos" });
  await app.press("id:fixture-read");
  await app.wait(100);
  const before = app.layout("id:stable-answer")!;
  await app.press("Complete turn");
  expect(app.texts()).toContain("Done: 1 answer mount");
  expect(Math.abs(app.layout("id:stable-answer")!.y - before.y)).toBeLessThan(1);
  const first = app.layout("id:image-0")!,
    sixth = app.layout("id:image-5")!,
    seventh = app.layout("id:image-6")!;
  expect(Math.abs(first.y - sixth.y)).toBeLessThan(1);
  expect(seventh.y).toBeGreaterThan(first.y);
  expect(app.layout("id:video")!.width).toBeGreaterThan(first.width * 5);
});

test("turn source helper preserves shell intent", async () => {
  const { describeCommand } = await import("../../src/lib/describe-command");
  expect(describeCommand("cat src/app.ts")).toEqual({ kind: "read", paths: ["src/app.ts"] });
  expect(describeCommand("rg 'sample' src")).toEqual({ kind: "search", pattern: "sample", paths: ["src"] });
  expect(describeCommand("node check.js")).toEqual({ kind: "run", command: "node check.js" });
});

test("manual folding keeps a visible work trigger in place while reading", async () => {
  const app = await open("fixtures/agent-turn.tsx", { width: 720, height: 800, platform: "macos" });
  await app.scroll("id:fixture-scroller", -40);
  const before = app.layout("id:fixture-turn:work")!;
  await app.press("id:fixture-turn:work");
  const after = app.layout("id:fixture-turn:work")!;
  expect(Math.abs(after.y - before.y)).toBeLessThan(1);
});

test("untouched answered work folds while unfinished answers remain open", async () => {
  const app = await open("fixtures/agent-turn-folds.tsx", { platform: "macos" });
  expect(app.accessibility("id:fold-turn:work")?.expanded).toBe(true);
  await app.press("Finish untouched");
  await app.wait(100);
  expect(app.accessibility("id:fold-turn:work")?.expanded).toBe(false);
  expect(app.accessibility("id:no-answer:work")?.expanded).toBe(true);
  expect(app.shows("id:fold-answer-text")).toBe(true);
});

test("run summaries deduplicate files and cap categories by source priority", async () => {
  const app = await open("fixtures/agent-turn-folds.tsx", { platform: "macos" });
  expect(app.texts()).toContain("Explored 1 file, edited 1, ran a command and 3 other actions");
  expect(app.shows("id:read-again")).toBe(false);
  await app.press("id:read-one:run");
  expect(app.accessibility("id:read-one:look")?.name).toBe("Read 1 file");
  expect(app.shows("id:read-again")).toBe(false);
  await app.press("Finish untouched");
  expect(app.accessibility("id:fold-turn:work")?.expanded).toBe(true);
  expect(app.accessibility("id:read-one:run")?.expanded).toBe(true);
  expect(app.texts()).toContain("Anchor captures: 1");
});

test("search reveals a folded run and a superseded attempt", async () => {
  const app = await open("fixtures/agent-turn-folds.tsx", { platform: "macos" });
  await app.press("Finish untouched");
  await app.wait(100);
  await app.press("Find read");
  expect(app.accessibility("id:fold-turn:work")?.expanded).toBe(true);
  expect(app.accessibility("id:read-one:run")?.expanded).toBe(true);
  expect(app.shows("id:read-again")).toBe(true);
  await app.press("Find attempt");
  expect(app.accessibility("id:attempt")?.expanded).toBe(true);
  expect(app.shows("id:old-run")).toBe(true);
});

test("automatic folding above the viewport restores the host reading anchor", async () => {
  const app = await open("fixtures/agent-turn-folds.tsx", { platform: "macos", width: 720, height: 800 });
  await app.press("Read answer");
  await app.wait(100);
  const before = app.layout("id:fold-answer-text")!;
  expect(app.layout("id:fold-turn:work")!.y).toBeLessThan(0);
  await app.press("Finish untouched");
  await app.wait(100);
  expect(Math.abs(app.layout("id:fold-answer-text")!.y - before.y)).toBeLessThan(1);
});

test("search fold keys distinguish intermediate content, trailing answers and steers", async () => {
  const { agentTurnFolds } = await import("../../src/components/agent-turn");
  const turn = {
    id: "search-turn",
    status: "done",
    parts: [
      { type: "tool" as const, id: "first", kind: "read", status: "done" as const },
      { type: "content" as const, id: "note", content: "Checking the sample." },
      { type: "tool" as const, id: "next", kind: "edit", status: "done" as const },
      { type: "steer" as const, id: "steer", content: "Keep it small." },
      { type: "tool" as const, id: "continued", kind: "read", status: "done" as const },
      { type: "content" as const, id: "answer", content: "Done." },
    ],
  };
  expect(agentTurnFolds(turn, "note")).toEqual(["search-turn:work"]);
  expect(agentTurnFolds(turn, "continued")).toEqual(["steer:continued"]);
  expect(agentTurnFolds(turn, "steer")).toEqual([]);
  expect(agentTurnFolds(turn, "answer")).toEqual([]);
});
