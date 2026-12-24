// Mirrors source exploration runs using completed read/search/list calls and explicit fold keys.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background p-4" };
const parts: AgentTurnPart[] = [
  { type: "tool", id: "read-a", kind: "read", status: "done", path: "src/app.ts" },
  { type: "tool", id: "read-b", kind: "read", status: "done", path: "src/view.ts" },
  ...["pending", "waiting", "ready"].map((pattern, index): AgentTurnPart => ({
    type: "tool",
    id: `search-${index}`,
    kind: "search",
    status: "done",
    pattern,
  })),
  { type: "tool", id: "read-many", kind: "command", status: "done", command: "cat a.ts b.ts c.ts d.ts" },
  { type: "tool", id: "command", kind: "command", status: "done", command: "acme check" },
  { type: "content", id: "answer", content: <Text>The sample is ready.</Text> },
];
mount(() => (
  <Window id="exploration" title="Exploration groups">
    <View class={classes.root}>
      <AgentTurn
        id="exploration"
        status="done"
        parts={parts}
        defaultFolds={{ "exploration:work": true, "read-a:run": true }}
      />
    </View>
  </Window>
));
