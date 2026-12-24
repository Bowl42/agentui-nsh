// Checks source exploration disclosure, unique file counts, break boundaries and search reveal keys.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
import { turnExplorations } from "../../src/internal/turn-exploration";
import { agentTurnFolds, type AgentTurnPart } from "../../src/components/agent-turn";
test("consecutive exploration opens six native rows beneath one summary", async () => {
  using app = await open("./fixtures/turn-exploration.tsx", { platform: "macos", width: 800, height: 1000 });
  expect(app.accessibility("id:read-a:look")?.name).toBe("Read 6 files, searched 3 times");
  expect(app.accessibility("id:read-a:look")?.expanded).toBe(false);
  expect(app.shows("id:read-b")).toBe(false);
  expect(app.shows("id:command")).toBe(true);
  await app.press("id:read-a:look");
  await app.waitUntil(() => app.accessibility("id:read-a:look")?.expanded === true);
  expect(app.layout("text:Read 6 files, searched 3 times")!.x).toBe(app.layout("id:read-a")!.x);
  const ids = ["read-a", "read-b", "search-0", "search-1", "search-2", "read-many"];
  for (let i = 0; i < ids.length; i++) {
    expect(app.shows(`id:${ids[i]}`)).toBe(true);
    expect(app.layout(`id:${ids[i]}`)!.x).toBe(app.layout("id:read-a:look")!.x + 24);
    if (i) expect(app.layout(`id:${ids[i]}`)!.y).toBeGreaterThan(app.layout(`id:${ids[i - 1]}`)!.y);
  }
  if (!(await isHeadless())) {
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/turn-exploration-${scheme}.png`);
    }
  }
  await app.press("id:read-a:look");
  await app.waitUntil(() => app.accessibility("id:read-a:look")?.expanded === false);
  expect(app.shows("id:read-many")).toBe(false);
});
test("exploration boundaries exclude live calls and deduplicate read paths", () => {
  const parts: AgentTurnPart[] = [
    { type: "tool", id: "a", kind: "read", status: "done", path: "src/app.ts" },
    { type: "tool", id: "b", kind: "command", status: "done", command: "cat src/app.ts src/view.ts" },
    { type: "tool", id: "live", kind: "search", status: "running", pattern: "ready" },
    { type: "tool", id: "c", kind: "read", status: "done", path: "src/next.ts" },
  ];
  expect(turnExplorations(parts).map((group) => [group.key, group.count.read])).toEqual([["a:look", 2]]);
  expect(agentTurnFolds({ id: "turn", parts }, "b")).toEqual(["turn:work", "a:run", "a:look"]);
});
