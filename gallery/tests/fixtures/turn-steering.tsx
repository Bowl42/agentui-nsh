// Steer bubbles share the user-message grid, typography and folding.
import { mount, View, Storage } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, UserMessage, UserMessageText, type AgentTurnPart } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4 gap-4" };
const steps = (length: number) => Array.from({ length }, (_, i) => `Step ${i + 1}: keep the public API unchanged.`).join("\n");
const grid =
  "Use the existing helper instead, keep the public API unchanged, and leave the old tests as they are so we can compare the two runs side by side afterwards.";
Storage.getItem("mode").then((mode) =>
  mount(() => {
    const parts: AgentTurnPart[] = [
      { type: "tool", id: "before", kind: "read", path: "src/app.ts", status: "done" },
      { type: "steer", id: "steer", content: mode === "long" ? steps(12) : mode === "over" ? steps(11) : grid, before: "1m 30s", duration: "40s" },
      { type: "tool", id: "after", kind: "read", path: "src/helper.ts", status: "done" },
      { type: "content", id: "answer", content: <Text>Updated the helper.</Text> },
    ];
    return (
      <Window id="main" title="Turn steering">
        <View class={classes.root}>
          <UserMessage>
            <UserMessageText testID="message">Make the build faster.</UserMessageText>
          </UserMessage>
          <AgentTurn id="turn" status="done" parts={parts} />
        </View>
      </Window>
    );
  }),
);
