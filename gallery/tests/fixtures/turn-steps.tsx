// Composes completed and live step sequences matching agentui's grouped work stories.
import { mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const content = (id: string, text: string): AgentTurnPart => ({
  type: "content",
  id,
  content: <Text size="base">{text}</Text>,
});
const prefix: AgentTurnPart[] = [
  content("intro", "Read the acme config, then build and test."),
  { type: "tool", id: "read-a", kind: "read", path: "config.ts", status: "done" },
  { type: "tool", id: "read-b", kind: "read", path: "package.json", status: "done" },
  { type: "tool", id: "listed", kind: "list", path: "src", status: "done" },
  content("plan", "Splitting vendor code once should cut the first load."),
  { type: "tool", id: "edit", kind: "edit", path: "config.ts", status: "done", added: 4, removed: 2 },
  { type: "tool", id: "build", kind: "command", command: "acme build", status: "done", output: "Build passed" },
];
mount(() => {
  const live = signal(false);
  const finished = signal(false);
  return (
    <Window id="steps" title="Grouped steps">
      <Scroll class={rootClass}>
        <Button
          onPress={() => {
            live.set(true);
            finished.set(false);
          }}
        >
          Run steps
        </Button>
        <Button onPress={() => finished.set(true)}>Finish steps</Button>
        <AgentTurn
          id="steps"
          status={live() && !finished() ? "running" : "done"}
          duration={live() && !finished() ? "47s" : "48s"}
          defaultFolds={{ "steps:work": true }}
          parts={[
            ...prefix,
            {
              type: "tool",
              id: "test",
              kind: "command",
              command: "acme test",
              status: live() && !finished() ? "running" : "error",
              exitCode: live() && !finished() ? undefined : 1,
              duration: "12s",
              output: Array.from({ length: 86 }, (_, i) => `Sample check ${i + 1}`)
                .concat(["Mismatch", "Expected sample", "Received sample", "Tests 1 failed"])
                .join("\n"),
            },
            ...(live() && !finished()
              ? []
              : [content("answer", "The build now splits vendor code once. One test needs review.")]),
          ]}
        />
      </Scroll>
    </Window>
  );
});
