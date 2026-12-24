// Composes source Search with native exploration and merged-edit reveal targets.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnHandle, type AgentTurnPart } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
export const parts: AgentTurnPart[] = [
  { type: "reasoning", id: "reasoning", status: "done", text: "Inspect the sample." },
  { type: "tool", id: "read:1", kind: "read", path: "src/config.ts", status: "done" },
  { type: "tool", id: "read:2", kind: "read", path: "src/cache.ts", status: "done" },
  { type: "content", id: "said", content: <Text>The cache changes each time.</Text> },
  { type: "tool", id: "run:1", kind: "command", command: "acme build", status: "done" },
  {
    type: "tool",
    id: "edit:1",
    kind: "edit",
    path: "src/cache.ts",
    status: "done",
    diff: "@@ -1 +1 @@\n-before\n+after",
  },
  { type: "tool", id: "edit:2", kind: "edit", path: "src/cache.ts", status: "done", diff: "@@ -3 +3 @@\n-old\n+new" },
  { type: "content", id: "answer", content: <Text>The cache is stable now.</Text> },
];
mount(() => {
  let handle: AgentTurnHandle;
  return (
    <Window id="search" title="Search grouped work">
      <View class={rootClass}>
        <Button onPress={() => handle.revealPart("read:2")}>Show read</Button>
        <Button onPress={() => handle.revealPart("edit:2")}>Show second edit</Button>
        <AgentTurn
          id="search"
          status="done"
          parts={parts}
          ref={(value) => {
            handle = value;
          }}
        />
      </View>
    </Window>
  );
});
