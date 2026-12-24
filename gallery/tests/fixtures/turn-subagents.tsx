// Caller-composed subagents exercise progress, nested turns and explicit outcomes without network work.
import { mount, signal, Scroll, View, platform } from "nsh";
import { Window } from "nsh/desktop";
import {
  AgentTurn,
  AgentTurnStep,
  AgentTurnResult,
  type AgentToolCall,
  type AgentTurnPart,
} from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-3";
function nested(done: boolean): AgentTurnPart[] {
  return [
    { type: "tool", id: "read-build", kind: "read", path: "build.ts", status: "done" },
    { type: "tool", id: "read-cache", kind: "read", path: "cache.ts", status: "done" },
    {
      type: "content",
      id: "said",
      content: () => (
        <Text size="2sm" tone="muted">
          The cache keys need review.
        </Text>
      ),
    },
    { type: "tool", id: "read-images", kind: "read", path: "images.ts", status: done ? "done" : "running" },
    ...(done
      ? [
          {
            type: "tool" as const,
            id: "profile",
            kind: "command",
            command: "acme build --profile",
            status: "done" as const,
          },
          { type: "tool" as const, id: "search", kind: "search", pattern: "resize(", status: "done" as const },
          {
            type: "content" as const,
            id: "result",
            content: () => (
              <View testID="report">
                <AgentTurnResult>Image optimization takes most of the build.</AgentTurnResult>
              </View>
            ),
          },
        ]
      : []),
  ];
}
function agent(
  id: string,
  title: string,
  status: AgentToolCall["status"],
  parts: AgentTurnPart[],
  outcome?: string,
  progress?: string,
): AgentToolCall {
  return {
    type: "tool",
    id,
    kind: "agent",
    title,
    status,
    outcome,
    progress,
    details: parts.length
      ? () => (
          <AgentTurn
            id={`${id}-nested`}
            status={status === "running" || status === "waiting" ? "running" : "done"}
            parts={parts}
          />
        )
      : undefined,
  };
}
mount(() => {
  const mode = signal("running");
  return (
    <Window id="main" title="Subagents">
      <Scroll class={rootClass}>
        <View class="flex-row gap-2">
          {["running", "done", "outcomes"].map((value) => (
            <Button onPress={() => mode.set(value)}>{value}</Button>
          ))}
        </View>
        <If
          when={mode() !== "outcomes"}
          else={
            <View>
              <AgentTurnStep part={agent("complete", "Explored the build", "done", nested(true), "3 steps")} />
              <AgentTurnStep part={agent("empty", "Explored the docs", "done", [], "No steps")} />
              <AgentTurnStep
                part={{
                  ...agent("failed", "Explored the deploy script", "error", nested(true), "Failed"),
                  exitCode: 9,
                  added: 4,
                }}
              />
              <AgentTurnStep part={agent("stopped", "Explored the notes", "done", nested(true), "Stopped")} />
              <AgentTurnStep
                part={agent(
                  "waiting",
                  "Exploring the cluster",
                  "waiting",
                  nested(false),
                  undefined,
                  "Wants to run acme inspect",
                )}
              />
            </View>
          }
        >
          <AgentTurn
            id="outer"
            status={mode() === "done" ? "done" : "running"}
            kinds={{ agent: (n) => `Explored with ${n} agents` }}
            defaultFolds={{ "outer:work": true }}
            parts={[
              { type: "content", id: "intro", content: <Text size="base">I will inspect the build and tests.</Text> },
              agent(
                "build",
                mode() === "done" ? "Explored the build" : "Exploring the build",
                mode() === "done" ? "done" : "running",
                nested(mode() === "done"),
                mode() === "done" ? "5 steps" : "3 steps",
                "Reading scripts/images.ts",
              ),
              agent(
                "tests",
                mode() === "done" ? "Explored the tests" : "Exploring the tests",
                mode() === "done" ? "done" : "running",
                [],
                mode() === "done" ? "No steps" : undefined,
                "Starting",
              ),
              agent(
                "ci",
                mode() === "done" || platform.idiom === "phone" ? "Explored the CI config" : "Exploring the CI config",
                mode() === "done" || platform.idiom === "phone" ? "done" : "running",
                Array.from({ length: 4 }, (_, i) => ({
                  type: "tool",
                  id: `ci-${i}`,
                  kind: "read",
                  path: `config-${i}.json`,
                  status: "done",
                })),
                "4 steps",
              ),
            ]}
          />
        </If>
      </Scroll>
    </Window>
  );
});
