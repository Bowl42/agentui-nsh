// Composes source steer timing and replaced-attempt lazy states with observable callbacks.
import { mount, signal, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart, type AgentToolCall } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const read = (id: string): AgentToolCall => ({ type: "tool", id, kind: "read", path: "src/app.ts", status: "done" });
const answer = (id: string): AgentTurnPart => ({ type: "content", id, content: <Text>Current answer</Text> });
function App() {
  const lazy = signal<"deferred" | "loading">("deferred"),
    calls = signal(0),
    loaded = signal(false);
  return (
    <Window id="attempts" title="Turn attempts">
      <Scroll class={rootClass}>
        <AgentTurn
          id="subagents"
          status="done"
          kinds={{ agent: (n) => `explored with ${n} agents` }}
          defaultFolds={{ "subagents:work": true }}
          parts={[
            ...[1, 2, 3].map((n): AgentTurnPart => ({
              type: "tool",
              id: `agent-${n}`,
              kind: "agent",
              status: "done",
              title: `Reviewed sample ${n}`,
            })),
            { type: "content", id: "sub-result", content: <Text>Two of them point to the cache.</Text> },
            read("sub-followup"),
            { type: "content", id: "sub-answer", content: <Text>Most of the time is spent loading.</Text> },
          ]}
        />
        <AgentTurn
          id="other-actions"
          status="done"
          labels={{ otherActions: (n) => `${n} more` }}
          kinds={{ web: () => "searched the web", review: (n) => `reviewed ${n} changes` }}
          defaultFolds={{ "other-actions:work": true }}
          parts={[
            read("cap-read-a"),
            { ...read("cap-read-b"), path: "src/other.ts" },
            { type: "tool", id: "cap-search", kind: "search", status: "done", pattern: "config" },
            ...[1, 2].map((n): AgentTurnPart => ({
              type: "tool",
              id: `cap-edit-${n}`,
              kind: "edit",
              status: "done",
              path: `src/file${n}.ts`,
            })),
            ...[1, 2, 3].map((n): AgentTurnPart => ({
              type: "tool",
              id: `cap-command-${n}`,
              kind: "command",
              status: "done",
              command: `acme check ${n}`,
            })),
            { type: "tool", id: "cap-web", kind: "web", status: "done" },
            { type: "tool", id: "cap-review", kind: "review", status: "done" },
            { type: "tool", id: "cap-other", status: "done" },
            answer("cap-answer"),
          ]}
        />
        <AgentTurn
          id="thinking-line"
          status="running"
          parts={[
            {
              type: "reasoning",
              id: "thought",
              status: "running",
              text: "**Planning the split**\n\nRead `src/app.ts` first. Then the tests.\n\n- half",
            },
          ]}
        />
        <AgentTurn
          id="replaced"
          status="done"
          defaultFolds={{ "replaced:work": true }}
          parts={[
            { type: "superseded", id: "old-attempt", parts: [read("old-read"), answer("old-answer")] },
            { type: "steer", id: "replacement-steer", content: "Use the helper", duration: "12s" },
            read("new-read"),
            answer("new-answer"),
          ]}
        />
        <AgentTurn
          id="steered"
          status="done"
          duration="2m 10s"
          parts={[
            read("before"),
            { type: "steer", id: "steer", content: "Use the existing helper", before: "1m 30s", duration: "40s" },
            read("after"),
            answer("answer"),
          ]}
        />
        <AgentTurn
          id="twice"
          status="done"
          parts={[
            read("twice-before"),
            { type: "steer", id: "first-steer", content: "Use the helper", before: "1m 30s", duration: "40s" },
            { type: "steer", id: "last-steer", content: "Keep the API unchanged", duration: "12s" },
            read("twice-after"),
            answer("twice-answer"),
          ]}
        />
        <AgentTurn
          id="live"
          status="running"
          startedAt={1000}
          parts={[
            read("live-before"),
            { type: "steer", id: "live-steer", content: "Use the existing helper", before: "1m 30s", startedAt: 58000 },
            { type: "tool", id: "live-command", kind: "command", command: "acme check", status: "running" },
          ]}
        />
        <AgentTurn
          id="lazy-turn"
          status="done"
          defaultFolds={{ "lazy-turn:work": true }}
          parts={[
            {
              type: "superseded",
              id: "lazy",
              parts: [],
              steps: lazy(),
              onLoadSteps: () => {
                calls.set(calls() + 1);
                lazy.set("loading");
              },
            },
            answer("lazy-answer"),
          ]}
        />
        <AgentTurn
          id="failed-turn"
          status="done"
          defaultFolds={{ "failed-turn:work": true, "failed-attempt": true }}
          parts={[
            {
              type: "superseded",
              id: "failed-attempt",
              parts: loaded() ? [{ type: "content", id: "loaded", content: <Text>Loaded attempt</Text> }] : [],
              steps: loaded() ? undefined : "error",
              onLoadSteps: () => loaded.set(true),
            },
            answer("failed-answer"),
          ]}
        />
        <Text>{`Loads ${calls()}`}</Text>
      </Scroll>
    </Window>
  );
}
mount(App);
