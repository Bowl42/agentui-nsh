// Composes resolved and unresolved command outcomes with collapsed and capped work summaries.
import { mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const command = (id: string, command: string, status: "done" | "error"): AgentTurnPart => ({
  type: "tool",
  id,
  kind: "command",
  command,
  status,
  exitCode: status === "error" ? 1 : undefined,
});
const answer = (id: string): AgentTurnPart => ({ type: "content", id, content: <Text>Sample answer</Text> });
const capped: AgentTurnPart[] = [
  ...[1, 2].map((n): AgentTurnPart => ({
    type: "tool",
    id: `read-${n}`,
    kind: "read",
    path: `src/file-${n}.ts`,
    status: "done",
  })),
  ...[1, 2].map((n): AgentTurnPart => ({
    type: "tool",
    id: `edit-${n}`,
    kind: "edit",
    path: `src/file-${n}.ts`,
    status: "done",
  })),
  command("build", "acme build", "done"),
  command("lint", "acme lint", "done"),
  command("check", "acme check", "error"),
  { type: "tool", id: "web", kind: "web", status: "done" },
  { type: "tool", id: "review", kind: "review", status: "done" },
  { type: "tool", id: "other", status: "done" },
  answer("answer"),
];
mount(() => {
  const retry = signal(false);
  return (
    <Window id="failures" title="Turn failures">
      <Scroll class={rootClass}>
        <Button onPress={() => retry.set(true)}>Finish retry</Button>
        <AgentTurn
          id="capped"
          status="done"
          parts={capped}
          kinds={{ web: () => "searched the web", review: (n) => `reviewed ${n} changes` }}
        />
        <AgentTurn
          id="resolved"
          status="done"
          defaultFolds={{ "resolved:work": true, "old:run": true }}
          parts={[
            command("old", "acme test", "error"),
            { type: "tool", id: "edit", kind: "edit", path: "src/app.ts", status: "done" },
            command("new", "acme test", "done"),
            answer("resolved-answer"),
          ]}
        />
        <AgentTurn
          id="stream-retry"
          status="done"
          defaultFolds={{ "stream-retry:work": true }}
          parts={[
            command("retry-old", " acme test ", "error"),
            { type: "steer", id: "retry-steer", content: "Try the sample again" },
            ...(retry() ? [command("retry-new", "acme test", "done")] : []),
            answer("retry-answer"),
          ]}
        />
      </Scroll>
    </Window>
  );
});
