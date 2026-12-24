// Pins source Search through exploration and merged-edit ancestors using the public handle.
import { expect, open, test } from "nsh/test";
import { agentTurnFolds, type AgentTurnPart } from "../../src/components/agent-turn";
test("Search reveals exploration and redirects a merged edit to its visible first row", async () => {
  using app = await open("./fixtures/turn-search-groups.tsx", { platform: "macos", width: 850, height: 900 });
  expect(app.accessibility("id:search:work")?.expanded).toBe(false);
  await app.press("Show read");
  expect(app.accessibility("id:search:work")?.expanded).toBe(true);
  expect(app.accessibility("id:reasoning:run")?.expanded).toBe(true);
  expect(app.accessibility("id:read:1:look")?.expanded).toBe(true);
  expect(app.shows("id:read:2")).toBe(true);
  expect(app.texts()).toContain("The cache changes each time.");
  expect(app.texts()).toContain("The cache is stable now.");
  await app.press("Show second edit");
  expect(app.accessibility("id:run:1:run")?.expanded).toBe(true);
  expect(app.accessibility("id:edit:1")?.expanded).toBe(true);
  expect(app.shows("id:edit:2")).toBe(false);
  expect(app.shows("text:after")).toBe(true);
  expect(app.shows("text:new")).toBe(true);
});
test("Search fold keys include exploration and merged-edit ancestors but exclude the answer", () => {
  const parts: AgentTurnPart[] = [
    { type: "reasoning", id: "reasoning", status: "done", text: "Inspect" },
    ...[1, 2].map((n): AgentTurnPart => ({
      type: "tool",
      id: `read:${n}`,
      kind: "read",
      path: `src/file${n}.ts`,
      status: "done",
    })),
    { type: "content", id: "said", content: "Intermediate" },
    { type: "tool", id: "run:1", kind: "command", command: "acme build", status: "done" },
    ...[1, 2].map((n): AgentTurnPart => ({
      type: "tool",
      id: `edit:${n}`,
      kind: "edit",
      path: "src/cache.ts",
      status: "done",
    })),
    { type: "content", id: "answer", content: "Answer" },
  ];
  expect(agentTurnFolds({ id: "search", parts }, "read:2")).toEqual(["search:work", "reasoning:run", "read:1:look"]);
  expect(agentTurnFolds({ id: "search", parts }, "said")).toEqual(["search:work"]);
  expect(agentTurnFolds({ id: "search", parts }, "edit:2")).toEqual(["search:work", "run:1:run", "edit:1"]);
  expect(agentTurnFolds({ id: "search", parts }, "answer")).toEqual([]);
});
