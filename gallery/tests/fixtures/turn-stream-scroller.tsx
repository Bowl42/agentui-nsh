// Replaces immutable part arrays while retaining the reader's run disclosure and final answer.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Button, Text, MessageScroller } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background p-4 gap-4", viewport: "h-48", history: "h-96" };
mount(() => {
  const stage = signal(0);
  const parts = (): AgentTurnPart[] => [
    { type: "tool", id: "read", kind: "read", status: "done", path: "src/app.ts" },
    { type: "tool", id: "edit", kind: "edit", status: stage() ? "done" : "running", path: "src/app.ts" },
    ...(stage() > 0
      ? [
          {
            type: "tool",
            id: "check",
            kind: "command",
            status: stage() > 1 ? "done" : "running",
            command: "acme check",
          } as AgentTurnPart,
        ]
      : []),
    ...(stage() > 1
      ? [
          {
            type: "content",
            id: "answer",
            content: <Text testID="stream-answer">The sample is ready.</Text>,
          } as AgentTurnPart,
        ]
      : []),
  ];
  return (
    <Window id="stream" title="Stream in conversation">
      <View class={classes.root}>
        <Button onPress={() => stage.set(stage() + 1)}>Next</Button>
        <View class={classes.viewport}>
          <MessageScroller each={["history", "turn"]} keyExtractor={(item) => item} testID="stream-scroller">
            {(item) => (
              <If
                when={item() === "turn"}
                else={
                  <View class={classes.history}>
                    <Text>Earlier context</Text>
                  </View>
                }
              >
                <AgentTurn
                  id="stream"
                  status={stage() > 2 ? "done" : "running"}
                  duration={stage() > 2 ? "6m 12s" : undefined}
                  parts={parts()}
                />
              </If>
            )}
          </MessageScroller>
        </View>
      </View>
    </Window>
  );
});
